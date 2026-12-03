# project-whiplash

Hardware telemetry, unified-memory headroom diagnostics, and split **AMD / NVIDIA** configuration presets for the **Whiplash** branch of the **VIctory** Direct3D 12 shader-translation runtime.

<p align="center">
<img width="1280" height="640" alt="images1" src="https://github.com/user-attachments/assets/da501fbf-ee7b-4652-9f9d-bcb6d1db7ab0" />
<img width="799" height="384" alt="images2" src="https://github.com/user-attachments/assets/393f29a2-9651-4885-8cba-7be3be310712" />

> [!IMPORTANT]
> This repository contains only open-source Rust profiling utilities and INI/TOML hardware presets. No game data, console executables, or proprietary SDK binaries are distributed.

## Hardware Split & Memory Budget

| GPU Vendor | Render Target | Recommended Envelope | Config Preset |
| --- | --- | --- | --- |
| **NVIDIA RTX** | 1440p -> 4K + Ray Tracing | 16 GB VRAM / 32–48 GB RAM | `configs/series_x_rt.toml` (`vendor = "nvidia"`) |
| **AMD RDNA3/4** | 1440p -> 4K + Ray Tracing | 16 GB VRAM / 32–48 GB RAM | `configs/series_x_rt.toml` (`vendor = "amd"`) |

<p align="center">
<img width="320" height="180" alt="images3" src="https://github.com/user-attachments/assets/dcd3c159-cccc-4f70-b0cc-529a735d21ec" />
<img width="718" height="427" alt="images4" src="https://github.com/user-attachments/assets/92131122-76c3-4450-8e8b-06ebe37fc67d" />


## Running the Rust Memory Guard

Split-pool PC architectures must absorb unified console allocations across discrete system RAM and GPU VRAM. Validate local headroom before launching a 1440p/4K RT session:

```bash
cargo run --release -- --ram 48 --vram 16 --vendor nvidia --rt
```

See `docs/unified_memory_notes.md` for pagefile sizing and shader-cache warm-up tips.
<img width="837" height="366" alt="images5" src="https://github.com/user-attachments/assets/1c9a4a00-7689-4889-9769-30e3a4b30782" />
<img width="1672" height="941" alt="images6" src="https://github.com/user-attachments/assets/6ac1d5d5-4a4d-495d-bd7d-65b99f91a2cd" />

