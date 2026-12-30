//! The app icon, drawn in code: window/Dock icon, `assets/AppIcon.icns` and `.ico`.

use eframe::egui::IconData;

/// Empty border as a fraction of the size. macOS icons leave about 10 %.
pub const MARGIN: f32 = if cfg!(target_os = "macos") { 100.0 / 1024.0 } else { 6.0 / 128.0 };

/// Rounded gruvbox square with three "text lines", designed on a 128 grid (box from 6 to 122).
pub fn app_icon(size: usize, margin: f32) -> IconData {
    const SS: usize = 4; // samples per axis, for smooth edges
    const BARS: [(f32, f32, f32, [u8; 3]); 3] = [
        (34.0, 46.0, 98.0, [0xfa, 0xbd, 0x2f]),
        (58.0, 68.0, 90.0, [0xbd, 0xae, 0x93]),
        (80.0, 90.0, 68.0, [0xbd, 0xae, 0x93]),
    ];
    let scale = 116.0 / (size as f32 * (1.0 - 2.0 * margin));
    let origin = 6.0 - size as f32 * margin * scale;
    let mut rgba = vec![0u8; size * size * 4];
    for (i, px) in rgba.chunks_exact_mut(4).enumerate() {
        let (x, y) = ((i % size) as f32, (i / size) as f32);
        let (mut sum, mut hits) = ([0u32; 3], 0u32);
        for s in 0..SS * SS {
            let u = origin + (x + ((s % SS) as f32 + 0.5) / SS as f32) * scale;
            let v = origin + (y + ((s / SS) as f32 + 0.5) / SS as f32) * scale;
            // distance to a rounded box centred at 64, half side 58, radius 26
            let (dx, dy) = ((u - 64.0).abs() - 32.0, (v - 64.0).abs() - 32.0);
            if dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) > 26.0 {
                continue;
            }
            let bar = BARS.iter().find(|b| u >= 30.0 && u <= b.2 && v >= b.0 && v <= b.1);
            let c = bar.map_or([0x28; 3], |b| b.3);
            (0..3).for_each(|k| sum[k] += c[k] as u32);
            hits += 1;
        }
        if hits > 0 {
            (0..3).for_each(|k| px[k] = (sum[k] / hits) as u8);
            px[3] = (hits * 255 / (SS * SS) as u32) as u8;
        }
    }
    IconData { rgba, width: size as u32, height: size as u32 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn png_bytes(size: usize, margin: f32) -> Vec<u8> {
        let icon = app_icon(size, margin);
        let mut data = Vec::new();
        let mut enc = png::Encoder::new(&mut data, icon.width, icon.height);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(&icon.rgba).unwrap();
        data
    }

    fn save(name: &str, bytes: Vec<u8>) {
        std::fs::write(format!("{}/assets/{name}", env!("CARGO_MANIFEST_DIR")), bytes).unwrap();
    }

    fn icns() -> Vec<u8> {
        let mut body = Vec::new();
        for (kind, size) in [
            (b"icp4", 16), (b"icp5", 32), (b"ic07", 128), (b"ic08", 256), (b"ic09", 512),
            (b"ic10", 1024), (b"ic11", 32), (b"ic12", 64), (b"ic13", 256), (b"ic14", 512),
        ] {
            let data = png_bytes(size, 100.0 / 1024.0);
            body.extend_from_slice(kind);
            body.extend_from_slice(&(data.len() as u32 + 8).to_be_bytes());
            body.extend_from_slice(&data);
        }
        let mut file = b"icns".to_vec();
        file.extend_from_slice(&(body.len() as u32 + 8).to_be_bytes());
        file.extend(body);
        file
    }

    /// Windows .ico: a directory of PNG images, one per size.
    fn ico() -> Vec<u8> {
        let images: Vec<(usize, Vec<u8>)> =
            [16, 24, 32, 48, 64, 128, 256].iter().map(|&s| (s, png_bytes(s, 6.0 / 128.0))).collect();
        let mut file = vec![0, 0, 1, 0, images.len() as u8, 0];
        let mut offset = 6 + 16 * images.len();
        for (size, data) in &images {
            let side = (*size % 256) as u8; // 0 means 256
            file.extend_from_slice(&[side, side, 0, 0, 1, 0, 32, 0]);
            file.extend_from_slice(&(data.len() as u32).to_le_bytes());
            file.extend_from_slice(&(offset as u32).to_le_bytes());
            offset += data.len();
        }
        images.into_iter().for_each(|(_, data)| file.extend(data));
        file
    }

    /// After changing the design: `cargo test regenerate_icons -- --ignored`
    #[test]
    #[ignore]
    fn regenerate_icons() {
        save("AppIcon.icns", icns());
        save("AppIcon.ico", ico());
    }
}
