# Unified Memory Budgeting Notes

- Console unified-memory workloads translate into parallel host RAM + dedicated VRAM allocations on desktop PCs.
- Allocate at least a 32 GB Windows pagefile on an NVMe drive when running 1440p -> 4K RT presets on 32 GB RAM hosts.
- Pre-warm the Direct3D 12 pipeline state cache before benchmarking frame pacing.
