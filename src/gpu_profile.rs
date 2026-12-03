#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuVendor {
    Nvidia,
    Amd,
}

impl GpuVendor {
    pub fn from_arg(raw: &str) -> Self {
        if raw.eq_ignore_ascii_case("amd") {
            Self::Amd
        } else {
            Self::Nvidia
        }
    }

    pub fn upscaler_label(self) -> &'static str {
        match self {
            Self::Nvidia => "Streamline DLSS SR/FG",
            Self::Amd => "RDNA FSR 3.1 / Shader Path",
        }
    }
}
