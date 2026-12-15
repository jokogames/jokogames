//! Renders one logo to the files a project ships: `joko-logos <logo.svg> <output folder>`.
//!
//! - `logo.svg`: the source, copied; the favicon of every page.
//! - `icon.ico`: 16 to 256 px, for the Windows program and its installer.
//! - `icon.icns`: 32 to 1024 px, for the macOS installer.
//! - `icon-32.png`, `icon-180.png`, `icon-192.png`, `icon-512.png`: pages, phones, the Linux program.
//! - `icon-64.rgba`: 64 x 64 raw pixels, what a window's title bar is given (no decoder needed).
//! - `icon.tga`: 64 px, for World of Warcraft addons.
//! - `foreground.png`: 432 px, the mark alone inside Android's safe zone (adaptive icon).

use std::{env, fs, path::Path};

use resvg::{tiny_skia, usvg};

fn main() {
    let mut args = env::args().skip(1);
    let (Some(source), Some(out)) = (args.next(), args.next()) else {
        eprintln!("usage: joko-logos <logo.svg> <output folder>");
        std::process::exit(2);
    };
    let out = Path::new(&out);
    fs::create_dir_all(out).expect("makes the output folder");
    let svg = fs::read_to_string(&source).expect("reads the logo");
    let logo = parse(&svg);
    write(out, "logo.svg", svg.as_bytes());

    let mut windows = ico::IconDir::new(ico::ResourceType::Icon);
    for size in [16, 24, 32, 48, 64, 128, 256] {
        let image = ico::IconImage::from_rgba_data(size, size, straight(&render(&logo, size)));
        windows.add_entry(ico::IconDirEntry::encode(&image).expect("encodes the size"));
    }
    let mut file = Vec::new();
    windows.write(&mut file).expect("writes the icon");
    write(out, "icon.ico", &file);

    write(out, "icon.icns", &icns(&logo));
    for size in [32, 180, 192, 512] {
        write(out, &format!("icon-{size}.png"), &png(&render(&logo, size)));
    }
    let small = straight(&render(&logo, 64));
    write(out, "icon-64.rgba", &small);
    write(out, "icon.tga", &tga(&small, 64));
    write(out, "foreground.png", &png(&foreground(&svg)));
}

fn parse(svg: &str) -> usvg::Tree {
    usvg::Tree::from_str(svg, &usvg::Options::default()).expect("the logo parses")
}

fn render(tree: &usvg::Tree, size: u32) -> tiny_skia::Pixmap {
    let mut pixmap = tiny_skia::Pixmap::new(size, size).expect("a size above zero");
    let scale = size as f32 / tree.size().width();
    resvg::render(tree, tiny_skia::Transform::from_scale(scale, scale), &mut pixmap.as_mut());
    pixmap
}

/// The logo without its tile (its first `rect`), small enough to survive any launcher's mask.
fn foreground(svg: &str) -> tiny_skia::Pixmap {
    let start = svg.find("<rect").expect("the logo starts with its tile");
    let end = start + svg[start..].find("/>").expect("the tile closes") + 2;
    let mark = parse(&format!("{}{}", &svg[..start], &svg[end..]));
    let mut pixmap = tiny_skia::Pixmap::new(432, 432).expect("a size above zero");
    let drawn = 432.0 * 0.68;
    let scale = drawn / 512.0;
    let margin = (432.0 - drawn) / 2.0;
    let place = tiny_skia::Transform::from_row(scale, 0.0, 0.0, scale, margin, margin);
    resvg::render(&mark, place, &mut pixmap.as_mut());
    pixmap
}

/// tiny-skia keeps its colors multiplied by their alpha; files want them straight.
fn straight(pixmap: &tiny_skia::Pixmap) -> Vec<u8> {
    pixmap
        .pixels()
        .iter()
        .flat_map(|pixel| {
            let color = pixel.demultiply();
            [color.red(), color.green(), color.blue(), color.alpha()]
        })
        .collect()
}

fn png(pixmap: &tiny_skia::Pixmap) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, pixmap.width(), pixmap.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Best);
    let mut writer = encoder.write_header().expect("writes the header");
    writer.write_image_data(&straight(pixmap)).expect("writes the pixels");
    drop(writer);
    out
}

/// macOS's icon: a header, then one PNG for each size, named by a type.
fn icns(logo: &usvg::Tree) -> Vec<u8> {
    let mut body = Vec::new();
    for (kind, size) in
        [(b"ic11", 32), (b"ic12", 64), (b"ic07", 128), (b"ic08", 256), (b"ic09", 512), (b"ic10", 1024)]
    {
        let image = png(&render(logo, size));
        body.extend_from_slice(kind);
        body.extend_from_slice(&(image.len() as u32 + 8).to_be_bytes());
        body.extend_from_slice(&image);
    }
    let mut file = b"icns".to_vec();
    file.extend_from_slice(&(body.len() as u32 + 8).to_be_bytes());
    file.extend_from_slice(&body);
    file
}

/// An uncompressed 32-bit TGA, its rows from the bottom up, as the game reads it.
fn tga(rgba: &[u8], size: u16) -> Vec<u8> {
    let mut file = vec![0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    file.extend_from_slice(&size.to_le_bytes());
    file.extend_from_slice(&size.to_le_bytes());
    file.extend_from_slice(&[32, 8]);
    for row in rgba.chunks_exact(size as usize * 4).rev() {
        for pixel in row.chunks_exact(4) {
            file.extend_from_slice(&[pixel[2], pixel[1], pixel[0], pixel[3]]);
        }
    }
    file
}

fn write(out: &Path, name: &str, bytes: &[u8]) {
    let path = out.join(name);
    fs::write(&path, bytes).expect("writes the file");
    println!("{} ({} bytes)", path.display(), bytes.len());
}
