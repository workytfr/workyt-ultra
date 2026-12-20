//! Assemblage PDF minimal, sans dépendance lourde : une image pleine page par page.
//!
//! Le front rend chaque page en PNG haute définition ; ici on décode, on aplatit
//! la transparence sur du blanc, on compresse en Flate et on écrit un PDF 1.4.

use flate2::{write::ZlibEncoder, Compression};
use std::io::{Cursor, Write};

pub struct RgbImage {
    pub width: u32,
    pub height: u32,
    pub rgb: Vec<u8>,
}

/// Décode un PNG (n'importe quel type de couleur) en RGB 8 bits sur fond blanc.
pub fn decode_png(bytes: &[u8]) -> Result<RgbImage, String> {
    let mut decoder = png::Decoder::new(Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder
        .read_info()
        .map_err(|e| format!("PNG illisible : {e}"))?;
    let size = reader
        .output_buffer_size()
        .ok_or_else(|| "PNG trop grand".to_string())?;
    let mut buf = vec![0u8; size];
    let info = reader
        .next_frame(&mut buf)
        .map_err(|e| format!("PNG illisible : {e}"))?;
    let (w, h) = (info.width, info.height);
    let px = (w as usize) * (h as usize);
    let data = &buf[..info.buffer_size()];
    let mut rgb = Vec::with_capacity(px * 3);
    // Mélange sur blanc : c = c*a + 255*(1-a)
    let over_white = |c: u8, a: u8| -> u8 {
        let (c, a) = (c as u32, a as u32);
        ((c * a + 255 * (255 - a) + 127) / 255) as u8
    };
    match info.color_type {
        png::ColorType::Rgba => {
            for p in data.chunks_exact(4) {
                rgb.push(over_white(p[0], p[3]));
                rgb.push(over_white(p[1], p[3]));
                rgb.push(over_white(p[2], p[3]));
            }
        }
        png::ColorType::Rgb => rgb.extend_from_slice(data),
        png::ColorType::GrayscaleAlpha => {
            for p in data.chunks_exact(2) {
                let g = over_white(p[0], p[1]);
                rgb.extend_from_slice(&[g, g, g]);
            }
        }
        png::ColorType::Grayscale => {
            for &g in data {
                rgb.extend_from_slice(&[g, g, g]);
            }
        }
        png::ColorType::Indexed => return Err("PNG indexé non pris en charge".into()),
    }
    Ok(RgbImage {
        width: w,
        height: h,
        rgb,
    })
}

fn deflate(data: &[u8]) -> Vec<u8> {
    let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
    enc.write_all(data).expect("écriture en mémoire");
    enc.finish().expect("écriture en mémoire")
}

/// Échappe une chaîne littérale PDF (en restant en ASCII : les accents passent en octal).
fn pdf_string(s: &str) -> String {
    let mut out = String::from("(");
    for ch in s.chars() {
        match ch {
            '(' | ')' | '\\' => {
                out.push('\\');
                out.push(ch);
            }
            c if (c as u32) < 0x80 && !c.is_control() => out.push(c),
            c if (c as u32) <= 0xFF => out.push_str(&format!("\\{:03o}", c as u32)),
            _ => out.push('?'),
        }
    }
    out.push(')');
    out
}

/// Construit le PDF. `page_w_pt`/`page_h_pt` sont en points (1/72 pouce).
pub fn build_pdf(images: &[RgbImage], page_w_pt: f64, page_h_pt: f64, title: &str) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut offsets: Vec<usize> = Vec::new();
    out.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");

    let n = images.len();
    // Numérotation : 1 catalogue, 2 arbre des pages, 3 infos, puis 3 objets par page.
    let page_id = |i: usize| 4 + i * 3;
    let content_id = |i: usize| 5 + i * 3;
    let image_id = |i: usize| 6 + i * 3;
    let total = 3 + n * 3;

    let push_obj = |out: &mut Vec<u8>, offsets: &mut Vec<usize>, body: &[u8]| {
        offsets.push(out.len());
        out.extend_from_slice(body);
    };

    push_obj(
        &mut out,
        &mut offsets,
        b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n",
    );
    let kids: Vec<String> = (0..n).map(|i| format!("{} 0 R", page_id(i))).collect();
    push_obj(
        &mut out,
        &mut offsets,
        format!(
            "2 0 obj\n<< /Type /Pages /Kids [{}] /Count {} >>\nendobj\n",
            kids.join(" "),
            n
        )
        .as_bytes(),
    );
    push_obj(
        &mut out,
        &mut offsets,
        format!(
            "3 0 obj\n<< /Title {} /Producer (Workyt Ultra) /Creator (Workyt Ultra) >>\nendobj\n",
            pdf_string(title)
        )
        .as_bytes(),
    );

    for (i, img) in images.iter().enumerate() {
        let page = format!(
            "{} 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {:.2} {:.2}] /Resources << /XObject << /Im{} {} 0 R >> >> /Contents {} 0 R >>\nendobj\n",
            page_id(i), page_w_pt, page_h_pt, i, image_id(i), content_id(i)
        );
        push_obj(&mut out, &mut offsets, page.as_bytes());

        let stream = format!(
            "q\n{:.2} 0 0 {:.2} 0 0 cm\n/Im{} Do\nQ\n",
            page_w_pt, page_h_pt, i
        );
        let mut obj = format!(
            "{} 0 obj\n<< /Length {} >>\nstream\n",
            content_id(i),
            stream.len()
        )
        .into_bytes();
        obj.extend_from_slice(stream.as_bytes());
        obj.extend_from_slice(b"endstream\nendobj\n");
        push_obj(&mut out, &mut offsets, &obj);

        let compressed = deflate(&img.rgb);
        let mut obj = format!(
            "{} 0 obj\n<< /Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode /Length {} >>\nstream\n",
            image_id(i), img.width, img.height, compressed.len()
        )
        .into_bytes();
        obj.extend_from_slice(&compressed);
        obj.extend_from_slice(b"\nendstream\nendobj\n");
        push_obj(&mut out, &mut offsets, &obj);
    }

    let xref_at = out.len();
    let mut xref = format!("xref\n0 {}\n0000000000 65535 f \n", total + 1);
    for off in &offsets {
        xref.push_str(&format!("{:010} 00000 n \n", off));
    }
    xref.push_str(&format!(
        "trailer\n<< /Size {} /Root 1 0 R /Info 3 0 R >>\nstartxref\n{}\n%%EOF\n",
        total + 1,
        xref_at
    ));
    out.extend_from_slice(xref.as_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiny_png() -> Vec<u8> {
        let mut bytes = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut bytes, 2, 1);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            let mut w = enc.write_header().unwrap();
            // un pixel orange opaque, un pixel noir transparent
            w.write_image_data(&[255, 106, 26, 255, 0, 0, 0, 0])
                .unwrap();
        }
        bytes
    }

    #[test]
    fn flattens_alpha_on_white() {
        let img = decode_png(&tiny_png()).unwrap();
        assert_eq!((img.width, img.height), (2, 1));
        assert_eq!(img.rgb, vec![255, 106, 26, 255, 255, 255]);
    }

    #[test]
    fn writes_valid_structure() {
        let img = decode_png(&tiny_png()).unwrap();
        let pdf = build_pdf(&[img], 595.28, 841.89, "Fiche été (test)");
        let text = String::from_utf8_lossy(&pdf);
        assert!(text.starts_with("%PDF-1.4"));
        assert!(text.contains("/Count 1"));
        assert!(text.contains("Fiche \\351t\\351 \\(test\\)"));
        assert!(text.trim_end().ends_with("%%EOF"));
        // l'offset de startxref pointe bien sur "xref"
        let sx = text.rfind("startxref\n").unwrap();
        let off: usize = text[sx + 10..].lines().next().unwrap().parse().unwrap();
        assert_eq!(&pdf[off..off + 4], b"xref");
    }
}
