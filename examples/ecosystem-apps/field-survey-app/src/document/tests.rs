use base64::Engine;
use serde_json::{Value, json};

use super::{STANDARD, run, sha256};

fn picture(width: u32) -> Vec<u8> {
    let mut data = Vec::new();
    png::Encoder::new(&mut data, width, 1)
        .write_header()
        .unwrap()
        .write_image_data(&vec![127; width as usize])
        .unwrap();
    data
}

fn report(image: &[u8]) -> Value {
    json!({
        "version": 1, "report_id": "X-42", "revision": 7,
        "records": [
            {"route": "东区", "checkpoint": "电表", "status": "issue", "note": "<script> & 低电压",
             "photo": {"id": "P-1", "revision": 1, "sha256": sha256(image), "png_base64": STANDARD.encode(image)}},
            {"route": "西区", "checkpoint": "电表", "status": "ok", "note": "正常"}
        ]
    })
}

#[test]
fn export_escapes_notes_and_preserves_check_order() {
    let doc = run("create", &report(&picture(5)).to_string()).unwrap();
    let html = run("export", &doc).unwrap();
    assert!(html.contains("&lt;script&gt; &amp; 低电压"));
    assert!(!html.contains("<script>"));
    assert!(html.find("东区").unwrap() < html.find("西区").unwrap());
    assert!(html.contains("default-src 'none'"));
    assert_eq!(html.matches("data:image/png;base64,").count(), 1);
}

#[test]
fn rejects_excessive_dimensions_and_damaged_crc_even_with_matching_hash() {
    let mut damaged = picture(2);
    *damaged.last_mut().unwrap() ^= 1;
    for data in [picture(2049), damaged] {
        assert!(run("create", &report(&data).to_string()).is_err());
    }
}

#[test]
fn validates_palette_transparency_and_chunk_names_without_losing_legal_variants() {
    use png::{ColorType, chunk};

    let accepts = |color: ColorType, chunks: &[(chunk::ChunkType, &[u8])]| {
        let mut data = Vec::new();
        let mut encoder = png::Encoder::new(&mut data, 1, 1);
        encoder.set_color(color);
        if color == ColorType::Indexed {
            encoder.set_palette(&b"abcdef"[..]);
        }
        let mut writer = encoder.write_header().unwrap();
        for &(kind, payload) in chunks {
            writer.write_chunk(kind, payload).unwrap();
        }
        writer.write_image_data(&vec![0; color.samples()]).unwrap();
        writer.finish().unwrap();
        run("create", &report(&data).to_string()).is_ok()
    };

    let palette = (chunk::PLTE, &b"abc"[..]);
    for gray in [ColorType::Grayscale, ColorType::GrayscaleAlpha] {
        assert!(!accepts(gray, &[palette]));
    }
    assert!(accepts(ColorType::Rgba, &[palette]));
    assert!(accepts(ColorType::Grayscale, &[(chunk::tRNS, &[0, 42])]));
    assert!(!accepts(
        ColorType::GrayscaleAlpha,
        &[(chunk::tRNS, &[0, 42])]
    ));
    assert!(accepts(ColorType::Rgb, &[palette, (chunk::tRNS, &[0; 6])]));
    assert!(!accepts(ColorType::Rgb, &[(chunk::tRNS, &[0; 7])]));
    for n in 0..=3 {
        assert_eq!(
            accepts(ColorType::Indexed, &[(chunk::tRNS, &vec![255; n])]),
            (1..=2).contains(&n)
        );
    }
    for name in [*b"0bad", *b"0bAd", *b"abcd", *b"vpAg"] {
        assert_eq!(
            accepts(ColorType::Rgb, &[(chunk::ChunkType(name), &[])]),
            name == *b"vpAg"
        );
    }
}

#[test]
fn rejects_missing_photos_invalid_fields_and_duplicate_keys() {
    let mut body = report(&picture(1));
    let valid = body.to_string();
    let duplicate = valid.replacen('{', r#"{"version":1,"#, 1);
    assert!(run("create", &duplicate).is_err());
    assert!(run("unknown", &valid).is_err());
    for (pointer, invalid) in [
        ("/version", json!(2)),
        ("/report_id", json!("../outside")),
        ("/revision", json!(0)),
        ("/records/0/photo", Value::Null),
        ("/records/0/photo/revision", json!(0)),
        ("/records/0/photo/png_base64", json!("%%%")),
        ("/records/0/status", json!("fault")),
        ("/records/0/note", json!("伪造\n新行")),
        ("/records/0/checkpoint", json!("x".repeat(129))),
    ] {
        let mut bad = body.clone();
        *bad.pointer_mut(pointer).unwrap() = invalid;
        assert!(run("create", &bad.to_string()).is_err(), "{pointer}");
    }
    body["records"][0]["photo"]["path"] = json!("/not/allowed");
    assert!(run("create", &body.to_string()).is_err());
}

#[test]
fn edit_never_wraps_or_crosses_routes() {
    let mut body = report(&picture(1));
    for revision in [1, u64::MAX] {
        body["revision"] = json!(revision);
        let document: Value =
            serde_json::from_str(&run("create", &body.to_string()).unwrap()).unwrap();
        let edit = json!({
            "document": document, "expected_revision": revision,
            "expected_sha256": document["report_sha256"],
            "route": "西区", "checkpoint": "电表", "status": "pending", "note": "待查"
        });
        let result = run("edit", &edit.to_string());
        if revision == u64::MAX {
            assert_eq!(result.unwrap_err(), "revision overflow");
        } else {
            let saved: Value = serde_json::from_str(&result.unwrap()).unwrap();
            assert_eq!(saved["report"]["records"][0], body["records"][0]);
            assert_eq!(saved["report"]["records"][1]["note"], "待查");
        }
    }
}
