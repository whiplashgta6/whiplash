use crate::gpu_profile::GpuVendor;
use crate::memory_pool::MemoryEnvelope;

pub fn format_report(vendor: GpuVendor, ram: u32, vram: u32, env: MemoryEnvelope) -> (bool, String) {
    let ok = ram >= env.min_ram_gb && vram >= env.min_vram_gb;
    let status = if ok { "PASS" } else { "TIGHT_HEADROOM" };
    let msg = format!(
        "project-whiplash | vendor={:?} ({}) | host={}GB/{}GB | target={}GB/{}GB (peak {}GB) -> {}",
        vendor,
        vendor.upscaler_label(),
        ram,
        vram,
        env.min_ram_gb,
        env.min_vram_gb,
        env.spike_ceiling_gb,
        status
    );
    (ok, msg)
}
