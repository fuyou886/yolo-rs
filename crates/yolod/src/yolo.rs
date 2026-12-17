//! YOLO output decode for dawan320.tflite.
//!
//! Model facts (read from the flatbuffer):
//!   input  [1, 320, 320, 3] float32 NHWC, values 0..1
//!   output [1, 11, 2100]   float32 -> 4 box + 7 class channels, 3 strides
//!          (2100 = 40*40 + 20*20 + 10*10 anchors)
//!
//! The daemon's fast path (0x1d8dc..0x1e590) only runs for this exact shape:
//! 3-D float output, dim0==1, dim1==11, dim2==2100, byte size 0x168f0.
//! Boxes are clamped to [0,1] (normalised to the 320 crop) and stored as
//! 24-byte records: x1,y1,x2,y2,score(f32),class(u32).
//!
//! Target pick (0x19208..0x19280): centre = (x1+x2)/2,(y1+y2)/2, L1 distance
//! to (0.5,0.5), gated per-axis and minimised — score is only a 0.25 cut.

/// Score cut-off: engine+0x28 is 0.25 (set right before the decode loop).
pub const SCORE_THRES: f32 = 0.25;

#[derive(Clone, Copy, Debug, Default)]
pub struct Detection {
    /// Normalised box corners, 0..1 over the 320 crop.
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
    pub score: f32,
    pub class: i32,
}

impl Detection {
    pub fn cx(&self) -> f32 {
        (self.x1 + self.x2) * 0.5
    }
    pub fn cy(&self) -> f32 {
        (self.y1 + self.y2) * 0.5
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Target {
    /// Normalised centre (0..1), same space the original's state holds.
    pub cx: f32,
    pub cy: f32,
    pub score: f32,
}

pub enum ElemType {
    F32,
    U8,
    I8,
}

/// Decode one YOLO head. `dims` is [1, C, A] (channel first, dawan320) or
/// [1, A, C]. Returns the number of detections pushed into `out`.
pub fn decode(
    data: &[u8],
    ty: ElemType,
    quant: (f32, i32),
    dims: &[i32],
    num_classes: i32,
    out: &mut Vec<Detection>,
) -> usize {
    out.clear();
    if dims.len() < 3 || num_classes <= 0 {
        return 0;
    }
    let d1 = dims[dims.len() - 2] as usize;
    let d2 = dims[dims.len() - 1] as usize;
    let (channels, anchors, ch_first) = if d1 < d2 {
        (d1, d2, true)
    } else {
        (d2, d1, false)
    };
    if channels < 5 || anchors == 0 {
        return 0;
    }
    let (scale, zp) = quant;

    let get = |i: usize| -> f32 {
        match ty {
            ElemType::F32 => {
                let o = i * 4;
                if o + 4 > data.len() {
                    0.0
                } else {
                    f32::from_le_bytes([data[o], data[o + 1], data[o + 2], data[o + 3]])
                }
            }
            ElemType::U8 => {
                if i >= data.len() {
                    0.0
                } else {
                    (data[i] as f32 - zp as f32) * scale
                }
            }
            ElemType::I8 => {
                if i >= data.len() {
                    0.0
                } else {
                    (data[i] as i8 as f32 - zp as f32) * scale
                }
            }
        }
    };

    for a in 0..anchors {
        let ch = |c: usize| -> f32 {
            if ch_first {
                get(c * anchors + a)
            } else {
                get(a * channels + c)
            }
        };
        let cx = ch(0);
        let cy = ch(1);
        let w = ch(2);
        let h = ch(3);

        if !(cx.is_finite() && cy.is_finite() && w.is_finite() && h.is_finite()) {
            continue;
        }
        // original sanity bound: |v| < 100000.0 ("0x47c35000") on all four
        const LIM: f32 = 100_000.0;
        if cx.abs() >= LIM || cy.abs() >= LIM || w.abs() >= LIM || h.abs() >= LIM {
            continue;
        }

        // argmax over the class channels, same > chain as 0x1e2e8..0x1e3cc
        let mut best = 0.0f32;
        let mut best_c = 0i32;
        for c in 0..num_classes as usize {
            let s = ch(4 + c);
            if s > best {
                best = s;
                best_c = c as i32;
            }
        }
        if best < SCORE_THRES {
            continue;
        }

        // box -> corners in model pixels (verified: ch0..3 hold 0..320 px,
        // e.g. cx 4.3..315.6, w 8.6..160.2 on the shipped model), clamp to
        // the 320 crop (the fcmgt/fmaxnm block at 0x1e494) then /320 into
        // the 0..1 space the state machine and aim use.
        let x1 = ((cx - w * 0.5) / 320.0).clamp(0.0, 1.0);
        let y1 = ((cy - h * 0.5) / 320.0).clamp(0.0, 1.0);
        let x2 = ((cx + w * 0.5) / 320.0).clamp(0.0, 1.0);
        let y2 = ((cy + h * 0.5) / 320.0).clamp(0.0, 1.0);
        if (x2 - x1) <= 0.0 || (y2 - y1) <= 0.0 {
            continue;
        }
        out.push(Detection {
            x1,
            y1,
            x2,
            y2,
            score: best,
            class: best_c,
        });
    }
    out.len()
}

/// Pick the target with the smallest L1 distance to screen centre among the
/// in-FOV ones (the vector loop at 0x19230..0x19280: `abs(centre-0.5)` sums).
/// `fov_x`/`fov_y` are normalised half-extents (roi / screen size).
pub fn pick_target(dets: &[Detection], fov_x: f32, fov_y: f32) -> Option<Target> {
    let mut best: Option<Target> = None;
    let mut best_key = f32::MAX;
    for d in dets {
        let cx = d.cx();
        let cy = d.cy();
        let dx = (cx - 0.5).abs();
        let dy = (cy - 0.5).abs();
        if dx > fov_x || dy > fov_y {
            continue;
        }
        let key = dx + dy;
        if key < best_key {
            best_key = key;
            best = Some(Target {
                cx,
                cy,
                score: d.score,
            });
        }
    }
    best
}