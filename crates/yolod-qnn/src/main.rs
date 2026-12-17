//! yolod_qnn — same daemon with the QNN HTP delegate (Snapdragon NPU).
//! run.sh picks this binary on qcom boards before falling back to yolod.

fn main() {
    yolod::run(yolod::Flavor::Qnn);
}