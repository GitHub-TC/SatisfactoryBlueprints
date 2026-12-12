// Versuch für die Kompression: wie klein wird der Blueprint-Body mit den einzelnen Stufen?
// Die C#-Fassung packt die Chunks mit `CompressionLevel.SmallestSize` (.NET-eigene Deflate),
// der Rust-Port mit flate2. Dieser Probe-Lauf zeigt, welche Stufe dem in der Datei steckenden
// Ergebnis am nächsten kommt; verglichen wird die Summe aller komprimierten Chunk-Größen.
//
//   cargo run -p sbpupdowngrade-core --example compress-probe -- "test/4x Mixer Mk6.sbp"

use std::fs;
use std::io::Write;

use flate2::write::ZlibEncoder;
use flate2::Compression;

use sbpupdowngrade_core::blueprint::{self, Blueprint};

const CHUNK_SIGNATURE: [u8; 4] = [0xC1, 0x83, 0x2A, 0x9E];

fn main() {
    let path = std::env::args().nth(1).expect("Pfad einer .sbp-Datei");
    let bp = Blueprint::load(&path).expect("Blueprint ließ sich nicht lesen");
    let file = fs::read(&path).expect("Datei ließ sich nicht lesen");

    println!("Body unkomprimiert: {} Bytes", bp.body.len());

    // Die in der Datei gespeicherten Chunk-Größen (12-Byte-Kopf, dann u64-Paare).
    let mut stored = 0usize;
    let mut chunks = 0usize;
    let mut pos = find_signature(&file).expect("kein Chunk-Kopf gefunden");

    // Chunk-Kopf: Signatur, Version, maximale Chunk-Größe, reserviert, Algorithmus, dann vier u64.
    const CHUNK_HEADER: usize = 16 + 1 + 4 * 8;

    while pos + CHUNK_HEADER <= file.len() {
        let compressed = u64::from_le_bytes([
            file[pos + 17],
            file[pos + 18],
            file[pos + 19],
            file[pos + 20],
            file[pos + 21],
            file[pos + 22],
            file[pos + 23],
            file[pos + 24],
        ]);

        stored += compressed as usize;
        chunks += 1;
        pos += CHUNK_HEADER + compressed as usize;
    }

    println!("in der Datei: {chunks} Chunks, {stored} Bytes komprimiert");

    // Dasselbe Spiel wie beim Schreiben: jeder 128-KiB-Brocken wird für sich gepackt.
    for level in [1u32, 3, 6, 7, 8, 9, 10] {
        let total: usize = blueprint::split_chunks(&bp.body, bp.chunk_max_size)
            .iter()
            .map(|chunk| pack(chunk, Compression::new(level)).len())
            .sum();

        println!("flate2 Stufe {level:>2} (Chunk für Chunk): {total} Bytes");
    }
}

fn pack(body: &[u8], level: Compression) -> Vec<u8> {
    let mut encoder = ZlibEncoder::new(Vec::new(), level);
    encoder.write_all(body).unwrap();
    encoder.finish().unwrap()
}

fn find_signature(file: &[u8]) -> Option<usize> {
    file.windows(4).position(|window| window == CHUNK_SIGNATURE)
}
