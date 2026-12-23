//! 采集线程送出的一帧麦克风 PCM16。

#[derive(Clone, Debug)]
pub struct CaptureFrame {
    pub pcm: Vec<i16>,
}
