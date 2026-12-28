use abitious_decmpfs::{
    build_section_payload, decode_pressed_data, read_section_info, Arch, Libc, Platform,
};
use std::{hint::black_box, time::Instant};

fn main() {
    for size in [64 << 10, 2 << 20] {
        // Fixed symbol records with a changing index and repeating names.
        let mut raw = Vec::with_capacity(size);
        for index in 0..size / 32 {
            raw.extend_from_slice(&(index as u64).to_le_bytes());
            raw.extend_from_slice(b"napi_register_module_v1\0");
        }
        assert_eq!(raw.len(), size);
        let encode =
            || build_section_payload(black_box(&raw), Platform::Linux, Arch::X64, Libc::Glibc, 3);
        let reference = encode();
        let info = read_section_info(&reference).expect("read pressed-data header");
        assert!(info.integrity_verified);
        assert_eq!(info.uncompressed_size, size as u64);
        assert_eq!(
            decode_pressed_data(&reference).as_deref(),
            Some(raw.as_slice())
        );

        let mut encode_ns = [0; 9];
        let mut decode_ns = [0; 9];
        for i in 0..encode_ns.len() {
            let start = Instant::now();
            let section = encode();
            encode_ns[i] = start.elapsed().as_nanos();
            assert_eq!(section, reference);

            let start = Instant::now();
            let decoded = decode_pressed_data(black_box(&section));
            decode_ns[i] = start.elapsed().as_nanos();
            assert_eq!(decoded.as_deref(), Some(raw.as_slice()));
        }
        for (phase, mut samples) in [("encode", encode_ns), ("decode", decode_ns)] {
            samples.sort_unstable();
            println!(
                "{phase} raw_bytes={size} section_bytes={} median_ns={} samples_ns={samples:?}",
                reference.len(),
                samples[4]
            );
        }
    }
    #[cfg(target_os = "linux")]
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        if let Some(peak) = status.lines().find(|line| line.starts_with("VmHWM:")) {
            println!("{peak}");
        }
    }
}
