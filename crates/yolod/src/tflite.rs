//! LiteRT / TensorFlow-Lite C API via dlopen("libtensorflowlite_jni.so").
//!
//! Function set is exactly what the original engine imported
//! (see the stripped ELF's .dynsym): model from file, options, interpreter,
//! tensors, quantization params, GPU delegate v2.

use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::ptr;

extern "C" {
    fn dlopen(filename: *const c_char, flag: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

const RTLD_NOW: c_int = 2;
const RTLD_GLOBAL: c_int = 0x100;

pub const TFLITE_FLOAT32: i32 = 1;
pub const TFLITE_UINT8: i32 = 3;
pub const TFLITE_INT8: i32 = 9;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct QuantParams {
    pub scale: f32,
    pub zero_point: i32,
}

/// Oversized opaque blob for TfLiteGpuDelegateOptionsV2.
/// The C default ctor returns the struct by hidden sret pointer; the real
/// struct is smaller than this (it is ~40 bytes on the NDK builds we saw).
#[repr(C)]
pub struct GpuOptions {
    pub raw: [u64; 32],
}

type FnModelCreateFromFile = unsafe extern "C" fn(*const c_char) -> *mut c_void;
type FnDelete = unsafe extern "C" fn(*mut c_void);
type FnOptionsCreate = unsafe extern "C" fn() -> *mut c_void;
type FnSetThreads = unsafe extern "C" fn(*mut c_void, c_int);
type FnAddDelegate = unsafe extern "C" fn(*mut c_void, *mut c_void);
type FnInterpCreate = unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void;
type FnAllocate = unsafe extern "C" fn(*mut c_void) -> c_int;
type FnGetCount = unsafe extern "C" fn(*mut c_void) -> c_int;
type FnGetTensor = unsafe extern "C" fn(*mut c_void, c_int) -> *mut c_void;
type FnTensorNumDims = unsafe extern "C" fn(*mut c_void) -> c_int;
type FnTensorDim = unsafe extern "C" fn(*mut c_void, c_int) -> c_int;
type FnTensorType = unsafe extern "C" fn(*mut c_void) -> c_int;
type FnTensorData = unsafe extern "C" fn(*mut c_void) -> *mut c_void;
type FnTensorByteSize = unsafe extern "C" fn(*mut c_void) -> usize;
type FnTensorQuant = unsafe extern "C" fn(*mut c_void) -> QuantParams;
type FnInvoke = unsafe extern "C" fn(*mut c_void) -> c_int;
type FnGpuOptionsDefault = unsafe extern "C" fn() -> GpuOptions;
type FnGpuCreate = unsafe extern "C" fn(*const GpuOptions) -> *mut c_void;
type FnGpuDelete = unsafe extern "C" fn(*mut c_void);

pub struct Tflite {
    _h: *mut c_void,
    _gpu: *mut c_void,
    model_create: FnModelCreateFromFile,
    model_delete: FnDelete,
    opt_create: FnOptionsCreate,
    opt_delete: FnDelete,
    opt_threads: FnSetThreads,
    opt_add_delegate: FnAddDelegate,
    interp_create: FnInterpCreate,
    interp_delete: FnDelete,
    allocate: FnAllocate,
    in_count: FnGetCount,
    in_tensor: FnGetTensor,
    out_count: FnGetCount,
    out_tensor: FnGetTensor,
    num_dims: FnTensorNumDims,
    dim: FnTensorDim,
    ty: FnTensorType,
    data: FnTensorData,
    byte_size: FnTensorByteSize,
    quant: FnTensorQuant,
    invoke: FnInvoke,
    gpu_default: Option<FnGpuOptionsDefault>,
    gpu_create: Option<FnGpuCreate>,
    gpu_delete: Option<FnGpuDelete>,
}

fn sym<T: Copy>(h: *mut c_void, name: &str) -> Option<T> {
    let c = CString::new(name).ok()?;
    let p = unsafe { dlsym(h, c.as_ptr()) };
    if p.is_null() {
        None
    } else {
        // Safety: caller guarantees T is the function pointer type stored there.
        Some(unsafe { std::mem::transmute_copy::<*mut c_void, T>(&p) })
    }
}

fn open(name: &str, global: bool) -> *mut c_void {
    let c = CString::new(name).unwrap_or_default();
    let flags = RTLD_NOW | if global { RTLD_GLOBAL } else { 0 };
    unsafe { dlopen(c.as_ptr(), flags) }
}

impl Tflite {
    pub fn load() -> Option<Tflite> {
        let mut h = open("libtensorflowlite_jni.so", true);
        if h.is_null() {
            if let Ok(exe) = std::fs::read_link("/proc/self/exe") {
                if let Some(dir) = exe.parent() {
                    let p = dir.join("libtensorflowlite_jni.so");
                    if let Ok(s) = CString::new(p.to_string_lossy().as_bytes()) {
                        h = unsafe { dlopen(s.as_ptr(), RTLD_NOW | RTLD_GLOBAL) };
                    }
                }
            }
        }
        if h.is_null() {
            return None;
        }
        // GPU delegate symbols live in the gpu jni lib when present.
        let gpu = open("libtensorflowlite_gpu_jni.so", true);

        macro_rules! need {
            ($n:literal, $t:ty) => {
                sym::<$t>(h, $n)?
            };
        }
        Some(Tflite {
            _h: h,
            _gpu: gpu,
            model_create: need!("TfLiteModelCreateFromFile", FnModelCreateFromFile),
            model_delete: need!("TfLiteModelDelete", FnDelete),
            opt_create: need!("TfLiteInterpreterOptionsCreate", FnOptionsCreate),
            opt_delete: need!("TfLiteInterpreterOptionsDelete", FnDelete),
            opt_threads: need!("TfLiteInterpreterOptionsSetNumThreads", FnSetThreads),
            opt_add_delegate: need!("TfLiteInterpreterOptionsAddDelegate", FnAddDelegate),
            interp_create: need!("TfLiteInterpreterCreate", FnInterpCreate),
            interp_delete: need!("TfLiteInterpreterDelete", FnDelete),
            allocate: need!("TfLiteInterpreterAllocateTensors", FnAllocate),
            in_count: need!("TfLiteInterpreterGetInputTensorCount", FnGetCount),
            in_tensor: need!("TfLiteInterpreterGetInputTensor", FnGetTensor),
            out_count: need!("TfLiteInterpreterGetOutputTensorCount", FnGetCount),
            out_tensor: need!("TfLiteInterpreterGetOutputTensor", FnGetTensor),
            num_dims: need!("TfLiteTensorNumDims", FnTensorNumDims),
            dim: need!("TfLiteTensorDim", FnTensorDim),
            ty: need!("TfLiteTensorType", FnTensorType),
            data: need!("TfLiteTensorData", FnTensorData),
            byte_size: need!("TfLiteTensorByteSize", FnTensorByteSize),
            quant: need!("TfLiteTensorQuantizationParams", FnTensorQuant),
            invoke: need!("TfLiteInterpreterInvoke", FnInvoke),
            gpu_default: sym::<FnGpuOptionsDefault>(gpu, "TfLiteGpuDelegateOptionsV2Default")
                .or_else(|| sym::<FnGpuOptionsDefault>(h, "TfLiteGpuDelegateOptionsV2Default")),
            gpu_create: sym::<FnGpuCreate>(gpu, "TfLiteGpuDelegateV2Create")
                .or_else(|| sym::<FnGpuCreate>(h, "TfLiteGpuDelegateV2Create")),
            gpu_delete: sym::<FnGpuDelete>(gpu, "TfLiteGpuDelegateV2Delete")
                .or_else(|| sym::<FnGpuDelete>(h, "TfLiteGpuDelegateV2Delete")),
        })
    }
}

pub struct OutputView {
    pub data: *const u8,
    pub byte_size: usize,
    pub dims: Vec<i32>,
    pub ty: i32,
    pub quant: QuantParams,
}

/// One loaded interpreter (one model).
pub struct Engine {
    pub lib: Tflite,
    pub model: *mut c_void,
    pub interp: *mut c_void,
    delegate: *mut c_void,
    delegate_delete: Option<unsafe extern "C" fn(*mut c_void)>,
    pub backend: &'static str,
    /// input tensor
    pub input: *mut c_void,
    pub in_ty: i32,
    pub in_quant: QuantParams,
    pub in_h: i32,
    pub in_w: i32,
    pub in_c: i32,
    pub in_nhwc: bool,
    /// output tensor 0
    pub out: *mut c_void,
    pub out_ty: i32,
    pub out_quant: QuantParams,
    pub out_dims: Vec<i32>,
    pub anchors: i32,
    pub num_classes: i32,
    pub single_output: bool,
}

unsafe impl Send for Engine {}

impl Engine {
    pub fn new(model_path: &str, want: &str, qnn_delegate: Option<*mut c_void>) -> Result<Engine, String> {
        let lib = Tflite::load().ok_or("dlopen libtensorflowlite_jni.so failed")?;
        let cpath = CString::new(model_path).map_err(|_| "bad path")?;
        let model = unsafe { (lib.model_create)(cpath.as_ptr()) };
        if model.is_null() {
            return Err(format!("model load failed: {model_path}"));
        }

        let mut delegate: *mut c_void = ptr::null_mut();
        let mut delegate_delete: Option<unsafe extern "C" fn(*mut c_void)> = None;
        let mut backend = "CPU";

        // backend selection follows the original: YOLOD_BACKEND unset/auto/gpu
        // tries GPU first, anything else = CPU; QNN delegate wins when handed in.
        if let Some(q) = qnn_delegate {
            delegate = q;
            backend = "QNN";
        }

        let mut interp: *mut c_void = ptr::null_mut();
        if delegate.is_null() && want != "cpu" {
            if let (Some(def), Some(create), Some(del)) =
                (lib.gpu_default, lib.gpu_create, lib.gpu_delete)
            {
                let opts = unsafe { def() };
                let d = unsafe { create(&opts) };
                if !d.is_null() {
                    let o = unsafe { (lib.opt_create)() };
                    if !o.is_null() {
                        unsafe {
                            (lib.opt_threads)(o, 1);
                            (lib.opt_add_delegate)(o, d);
                        }
                        interp = unsafe { (lib.interp_create)(model, o) };
                        unsafe { (lib.opt_delete)(o) };
                        if !interp.is_null() && unsafe { (lib.allocate)(interp) } == 0 {
                            delegate = d;
                            delegate_delete = Some(del);
                            backend = "GPU";
                        } else {
                            if !interp.is_null() {
                                unsafe { (lib.interp_delete)(interp) };
                                interp = ptr::null_mut();
                            }
                            unsafe { del(d) };
                        }
                    }
                }
            }
        }

        if interp.is_null() {
            let threads = std::env::var("YOLOD_CPU_THREADS")
                .ok()
                .and_then(|s| s.parse::<i32>().ok())
                .map(|n| n.clamp(1, 8))
                .unwrap_or(8);
            let o = unsafe { (lib.opt_create)() };
            if o.is_null() {
                unsafe { (lib.model_delete)(model) };
                return Err("options create failed".into());
            }
            unsafe {
                (lib.opt_threads)(o, threads);
                if !delegate.is_null() {
                    (lib.opt_add_delegate)(o, delegate);
                }
            }
            interp = unsafe { (lib.interp_create)(model, o) };
            unsafe { (lib.opt_delete)(o) };
            if interp.is_null() {
                unsafe { (lib.model_delete)(model) };
                return Err("interpreter create failed".into());
            }
            if unsafe { (lib.allocate)(interp) } != 0 {
                unsafe {
                    (lib.interp_delete)(interp);
                    (lib.model_delete)(model);
                }
                return Err("allocate tensors failed".into());
            }
            if !delegate.is_null() && backend == "CPU" {
                backend = if qnn_delegate.is_some() { "QNN" } else { "CPU" };
            }
        }

        let in_count = unsafe { (lib.in_count)(interp) };
        let out_count = unsafe { (lib.out_count)(interp) };
        if in_count != 1 || out_count <= 0 {
            unsafe {
                (lib.interp_delete)(interp);
                (lib.model_delete)(model);
            }
            return Err(format!("bad tensor counts in={in_count} out={out_count}"));
        }
        let input = unsafe { (lib.in_tensor)(interp, 0) };
        if input.is_null() {
            unsafe {
                (lib.interp_delete)(interp);
                (lib.model_delete)(model);
            }
            return Err("no input tensor".into());
        }
        let in_ty = unsafe { (lib.ty)(input) };
        let in_quant = unsafe { (lib.quant)(input) };
        let nd = unsafe { (lib.num_dims)(input) };
        if nd != 4 {
            unsafe {
                (lib.interp_delete)(interp);
                (lib.model_delete)(model);
            }
            return Err("input not 4-D".into());
        }
        let mut dims = [0i32; 4];
        for (i, d) in dims.iter_mut().enumerate() {
            *d = unsafe { (lib.dim)(input, i as c_int) };
        }
        // [1,H,W,3] NHWC or [1,3,H,W] NCHW
        let (in_h, in_w, in_c, in_nhwc) = if dims[3] == 3 {
            (dims[1], dims[2], 3, true)
        } else if dims[1] == 3 {
            (dims[2], dims[3], 3, false)
        } else {
            (0, 0, 0, true)
        };
        if in_h != 320 || in_w != 320 || in_c != 3 {
            unsafe {
                (lib.interp_delete)(interp);
                (lib.model_delete)(model);
            }
            return Err(format!("input shape {:?} not 320x320x3", dims));
        }

        let out = unsafe { (lib.out_tensor)(interp, 0) };
        if out.is_null() {
            unsafe {
                (lib.interp_delete)(interp);
                (lib.model_delete)(model);
            }
            return Err("no output tensor".into());
        }
        let out_ty = unsafe { (lib.ty)(out) };
        let out_quant = unsafe { (lib.quant)(out) };
        let ond = unsafe { (lib.num_dims)(out) };
        let mut odims = Vec::new();
        for i in 0..ond {
            odims.push(unsafe { (lib.dim)(out, i) });
        }
        let channels = if odims.len() >= 2 {
            odims[odims.len() - 2].min(odims[odims.len() - 1])
        } else {
            0
        };
        let anchors = if odims.len() >= 2 {
            odims[odims.len() - 2].max(odims[odims.len() - 1])
        } else {
            0
        };
        let num_classes = (channels.max(5) - 4).max(0);

        // Fast path gate from 0x1d8dc: only model name dawan320.tflite,
        // NHWC 320x320, single FLOAT32 output of shape [1,11,2100]
        // (byte size 0x168f0 = 2100*11*4). Anything else falls back to the
        // generic tensor reader.
        let base = model_path.rsplit('/').next().unwrap_or(model_path);
        let single_output = base == "dawan320.tflite"
            && in_nhwc
            && in_h == 320
            && in_w == 320
            && out_count == 1
            && out_ty == TFLITE_FLOAT32
            && odims.as_slice() == [1, 11, 2100]
            && unsafe { (lib.byte_size)(out) } == 0x168f0;

        Ok(Engine {
            lib,
            model,
            interp,
            delegate,
            delegate_delete,
            backend: match backend {
                "GPU" => "gpu",
                "QNN" => "qnn",
                _ => "CPU",
            },
            input,
            in_ty,
            in_quant,
            in_h,
            in_w,
            in_c,
            in_nhwc,
            out,
            out_ty,
            out_quant,
            out_dims: odims,
            anchors,
            num_classes,
            single_output,
        })
    }

    /// Copy 320x320x3 normalised RGB into the input tensor, converting to the
    /// tensor type (float32 / uint8 / int8 with the model's quantisation).
    pub fn fill_input(&mut self, rgb: &[f32]) {
        let n = 320 * 320 * 3;
        if rgb.len() < n {
            return;
        }
        let ptr = unsafe { (self.lib.data)(self.input) } as *mut u8;
        if ptr.is_null() {
            return;
        }
        let bytes = unsafe { (self.lib.byte_size)(self.input) };
        match self.in_ty {
            TFLITE_FLOAT32 => {
                let out = unsafe { std::slice::from_raw_parts_mut(ptr as *mut f32, (bytes / 4).min(n)) };
                if self.in_nhwc {
                    for i in 0..out.len().min(n) {
                        out[i] = rgb[i];
                    }
                } else {
                    // NCHW: plane-major
                    let plane = 320 * 320;
                    for i in 0..320 * 320 {
                        out[i] = rgb[i * 3];
                        out[plane + i] = rgb[i * 3 + 1];
                        out[2 * plane + i] = rgb[i * 3 + 2];
                    }
                }
            }
            TFLITE_UINT8 => {
                let scale = if self.in_quant.scale > 0.0 { self.in_quant.scale } else { 1.0 / 255.0 };
                let zp = self.in_quant.zero_point as f32;
                let out = unsafe { std::slice::from_raw_parts_mut(ptr, bytes.min(n)) };
                for i in 0..out.len().min(n) {
                    let v = (rgb[i] / scale + zp).round().clamp(0.0, 255.0) as u8;
                    out[i] = v;
                }
            }
            TFLITE_INT8 => {
                let scale = if self.in_quant.scale > 0.0 { self.in_quant.scale } else { 1.0 / 127.0 };
                let zp = self.in_quant.zero_point as f32;
                let out = unsafe { std::slice::from_raw_parts_mut(ptr, bytes.min(n)) };
                for i in 0..out.len().min(n) {
                    let v = (rgb[i] / scale + zp).round().clamp(-128.0, 127.0) as i8;
                    out[i] = v as u8;
                }
            }
            _ => {}
        }
    }

    pub fn invoke(&self) -> bool {
        unsafe { (self.lib.invoke)(self.interp) == 0 }
    }

    pub fn output(&self) -> Option<OutputView> {
        let data = unsafe { (self.lib.data)(self.out) } as *const u8;
        if data.is_null() {
            return None;
        }
        let byte_size = unsafe { (self.lib.byte_size)(self.out) };
        Some(OutputView {
            data,
            byte_size,
            dims: self.out_dims.clone(),
            ty: self.out_ty,
            quant: self.out_quant,
        })
    }

    pub fn out_elem_type(&self) -> Option<crate::yolo::ElemType> {
        match self.out_ty {
            TFLITE_FLOAT32 => Some(crate::yolo::ElemType::F32),
            TFLITE_UINT8 => Some(crate::yolo::ElemType::U8),
            TFLITE_INT8 => Some(crate::yolo::ElemType::I8),
            _ => None,
        }
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        unsafe {
            if let Some(del) = self.delegate_delete {
                if !self.delegate.is_null() {
                    del(self.delegate);
                }
            }
            if !self.interp.is_null() {
                (self.lib.interp_delete)(self.interp);
            }
            if !self.model.is_null() {
                (self.lib.model_delete)(self.model);
            }
        }
    }
}

/// Helper used by the check mode / diagnostics.
pub fn cstr_lossy(p: *const c_char) -> String {
    if p.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(p).to_string_lossy().into_owned() }
    }
}