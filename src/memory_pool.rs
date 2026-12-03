#[derive(Debug, Clone, Copy)]
pub struct MemoryEnvelope {
    pub min_ram_gb: u32,
    pub min_vram_gb: u32,
    pub spike_ceiling_gb: u32,
}

pub fn target_envelope(ray_tracing: bool, target_4k: bool) -> MemoryEnvelope {
    match (ray_tracing, target_4k) {
        (true, true) => MemoryEnvelope { min_ram_gb: 48, min_vram_gb: 16, spike_ceiling_gb: 54 },
        (true, false) => MemoryEnvelope { min_ram_gb: 32, min_vram_gb: 16, spike_ceiling_gb: 44 },
        (false, true) => MemoryEnvelope { min_ram_gb: 32, min_vram_gb: 12, spike_ceiling_gb: 38 },
        (false, false) => MemoryEnvelope { min_ram_gb: 24, min_vram_gb: 12, spike_ceiling_gb: 30 },
    }
}
