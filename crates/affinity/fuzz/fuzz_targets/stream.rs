#![no_main]

use libfuzzer_sys::fuzz_target;

// The doc.dat object stream and the model built from it, wrapped in a stored archive entry so
// mutations reach the tagged grammar instead of the archive's checksum.
fuzz_target!(|stream: &[u8]| {
    let _ = vectorwaraq_affinity::stream::parse(stream);
    let file = vectorwaraq_affinity::synth::container(&[("doc.dat", stream, vectorwaraq_affinity::synth::Method::Stored)], None);
    let _ = vectorwaraq_affinity::read(&file, vectorwaraq_affinity::Limits { max_entry: 16 << 20, max_total: 64 << 20 });
});
