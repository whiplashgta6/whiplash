mod gpu_profile;
mod memory_pool;
mod telemetry;

use gpu_profile::GpuVendor;
use memory_pool::target_envelope;
use telemetry::format_report;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut ram: u32 = 32;
    let mut vram: u32 = 16;
    let mut vendor = GpuVendor::Nvidia;
    let mut rt = true;
    let mut target_4k = true;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--ram" if i + 1 < args.len() => { ram = args[i + 1].parse().unwrap_or(32); i += 1; }
            "--vram" if i + 1 < args.len() => { vram = args[i + 1].parse().unwrap_or(16); i += 1; }
            "--vendor" if i + 1 < args.len() => { vendor = GpuVendor::from_arg(&args[i + 1]); i += 1; }
            "--no-rt" => { rt = false; }
            "--1440p" => { target_4k = false; }
            _ => {}
        }
        i += 1;
    }

    let env = target_envelope(rt, target_4k);
    let (ok, report) = format_report(vendor, ram, vram, env);
    println!("{}", report);
    if !ok {
        std::process::exit(1);
    }
}
