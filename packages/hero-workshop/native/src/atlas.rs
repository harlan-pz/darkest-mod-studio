use crate::{err, Result};
use serde::Serialize;
use std::io::Cursor;

#[derive(Debug, Serialize, Clone)]
pub struct Region {
    pub name: String,
    pub file: String,
    pub rotate: bool,
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
    pub ow: usize,
    pub oh: usize,
    pub dx: usize,
    pub dy: usize,
}
#[derive(Debug, Serialize)]
pub struct Atlas {
    pub width: usize,
    pub height: usize,
    pub regions: Vec<Region>,
}
fn pair(line: Option<&str>, key: &str) -> Result<(usize, usize)> {
    let (a, b) = line
        .and_then(|l| l.strip_prefix(key))
        .and_then(|l| l.split_once(','))
        .ok_or_else(|| format!("缺少图集字段 {key}"))?;
    let read = |s: &str| {
        s.trim()
            .parse::<usize>()
            .ok()
            .filter(|v| *v <= 16384)
            .ok_or_else(|| format!("图集尺寸或坐标无效 {s}"))
    };
    Ok((read(a)?, read(b)?))
}
pub fn safe(s: &str) -> String {
    s.chars()
        .take(48)
        .map(|c| {
            if c.is_alphanumeric() || "_-".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect()
}
pub fn parse(data: &str) -> Result<Atlas> {
    let mut lines = data
        .trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty());
    if !lines
        .next()
        .is_some_and(|s| s.to_lowercase().ends_with(".png"))
    {
        return Err("图集缺少 PNG 页".into());
    }
    let (width, height) = pair(lines.next(), "size:")?;
    for key in ["format:", "filter:", "repeat:"] {
        if !lines.next().is_some_and(|s| s.starts_with(key)) {
            return Err(format!("图集缺少 {key}"));
        }
    }
    let mut regions = vec![];
    let mut total = 0;
    while let Some(name) = lines.next() {
        let rotate = match lines
            .next()
            .and_then(|s| s.strip_prefix("rotate:"))
            .map(str::trim)
        {
            Some("true") => true,
            Some("false") => false,
            _ => return Err(format!("{name} 无法读取旋转信息，仅支持单页图集")),
        };
        let (x, y) = pair(lines.next(), "xy:")?;
        let (w, h) = pair(lines.next(), "size:")?;
        let (ow, oh) = pair(lines.next(), "orig:")?;
        let (dx, dy) = pair(lines.next(), "offset:")?;
        if !lines.next().is_some_and(|s| s.starts_with("index:")) {
            return Err(format!("{name} 缺少 index"));
        }
        let (pw, ph) = if rotate { (h, w) } else { (w, h) };
        total += ow * oh;
        if w * h == 0
            || x + pw > width
            || y + ph > height
            || dx + w > ow
            || dy + h > oh
            || total > 64_000_000
            || regions.len() >= 2048
        {
            return Err(format!("部件越界或过大 {name}"));
        }
        let file = format!("{:03}_{}.png", regions.len() + 1, safe(name));
        regions.push(Region {
            name: name.to_owned(),
            file,
            rotate,
            x,
            y,
            w,
            h,
            ow,
            oh,
            dx,
            dy,
        });
    }
    if regions.is_empty() {
        return Err("图集没有部件".into());
    }
    Ok(Atlas {
        width,
        height,
        regions,
    })
}

pub struct Image {
    pub w: usize,
    pub h: usize,
    pub rgba: Vec<u8>,
}
impl Image {
    pub fn decode(data: &[u8], w: usize, h: usize) -> Result<Self> {
        let mut decoder = png::Decoder::new(Cursor::new(data));
        decoder.set_transformations(png::Transformations::normalize_to_color8());
        let mut reader = decoder.read_info().map_err(err)?;
        let (a, b) = reader.info().size();
        if (a as usize, b as usize) != (w, h) || w * h > 32_000_000 {
            return Err(format!("需要 {w}×{h}，实际 {a}×{b}，单图最多 3200 万像素"));
        }
        let mut buf = vec![0; reader.output_buffer_size().ok_or("图像过大")?];
        let info = reader.next_frame(&mut buf).map_err(err)?;
        use png::ColorType::*;
        let rgba = match info.color_type {
            Rgba => buf,
            Rgb => buf
                .chunks_exact(3)
                .flat_map(|p| [p[0], p[1], p[2], 255])
                .collect(),
            GrayscaleAlpha => buf
                .chunks_exact(2)
                .flat_map(|p| [p[0], p[0], p[0], p[1]])
                .collect(),
            Grayscale => buf.iter().flat_map(|v| [*v, *v, *v, 255]).collect(),
            _ => return Err("不支持此 PNG 格式".into()),
        };
        Ok(Self { w, h, rgba })
    }
    pub fn encode(&self) -> Result<Vec<u8>> {
        let mut out = vec![];
        {
            let mut enc = png::Encoder::new(&mut out, self.w as u32, self.h as u32);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            enc.set_compression(png::Compression::Fast);
            let mut writer = enc.write_header().map_err(err)?;
            writer.write_image_data(&self.rgba).map_err(err)?;
            writer.finish().map_err(err)?;
        }
        Ok(out)
    }
    pub fn premultiplied(&self) -> bool {
        self.rgba
            .chunks_exact(4)
            .all(|px| px[..3].iter().all(|v| *v <= px[3]))
    }
    pub fn alpha(&mut self, pack: bool) {
        for px in self.rgba.chunks_exact_mut(4) {
            let a = px[3] as u32;
            if a == 255 || (!pack && a == 0) {
                continue;
            }
            for c in &mut px[..3] {
                let v = *c as u32;
                *c = if pack {
                    (v * a + 127) / 255
                } else {
                    ((v * 255 + a / 2) / a).min(255)
                } as u8;
            }
        }
    }
}
impl Region {
    // Atlas rotation is counterclockwise. Trim offsets start at the bottom left.
    fn pixels(&self, stride: usize, mut copy: impl FnMut(usize, usize)) {
        for j in 0..self.h {
            for i in 0..self.w {
                let (u, v) = if self.rotate {
                    (j, self.w - 1 - i)
                } else {
                    (i, j)
                };
                let dst = ((self.y + v) * stride + self.x + u) * 4;
                let src = ((self.oh - self.dy - self.h + j) * self.ow + self.dx + i) * 4;
                copy(dst, src)
            }
        }
    }
    pub fn extract(&self, img: &Image) -> Image {
        let mut part = Image {
            w: self.ow,
            h: self.oh,
            rgba: vec![0; self.ow * self.oh * 4],
        };
        self.pixels(img.w, |d, s| {
            part.rgba[s..s + 4].copy_from_slice(&img.rgba[d..d + 4])
        });
        part
    }
    pub fn paste(&self, img: &mut Image, part: &Image) -> Result<()> {
        if self.w != self.ow || self.h != self.oh {
            let top = self.oh - self.dy - self.h;
            if part.rgba.chunks_exact(4).enumerate().any(|(i, p)| {
                p[3] != 0
                    && (!(self.dx..self.dx + self.w).contains(&(i % self.ow))
                        || !(top..top + self.h).contains(&(i / self.ow)))
            }) {
                return Err(format!("{} 超出图集原始裁剪范围", self.file));
            }
        }
        self.pixels(img.w, |d, s| {
            img.rgba[d..d + 4].copy_from_slice(&part.rgba[s..s + 4])
        });
        Ok(())
    }
}
