//! Writes `target/screenshot-report.html`, a page that shows the saved picture, the new
//! picture and the difference side by side. The pictures are stored inside the page,
//! so it is a single file that you can download or send to someone.

use std::fmt::Write;
use std::io::Cursor;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use base64::{Engine, prelude::BASE64_STANDARD};
use image::{ImageFormat, RgbaImage};

/// The results so far. A `static` lives as long as the program, so both tests share it.
static RESULTS: Mutex<String> = Mutex::new(String::new());

/// Adds one result and writes the page again.
pub fn add(name: &str, passed: bool, percent: f64, pictures: [&RgbaImage; 3]) {
    let mut results = RESULTS.lock().unwrap_or_else(PoisonError::into_inner);

    let (class, status) = if passed {
        ("passed", "Passed")
    } else {
        ("failed", "Failed")
    };
    // `write!` works like `format!`, but adds to an existing text.
    // Writing to a `String` cannot fail, so `unwrap` is safe here.
    write!(
        results,
        r#"<section><h2>{name} theme <b class="{class}">{status}</b></h2>
<p>{percent:.2}% of the pixels are different.</p><div class="row">"#
    )
    .unwrap();
    for (title, picture) in ["Expected", "Actual", "Difference"].iter().zip(pictures) {
        let data = as_base64_png(picture);
        write!(
            results,
            r#"<figure><figcaption>{title}</figcaption>
<img alt="{title}, {name} theme" src="data:image/png;base64,{data}"></figure>"#
        )
        .unwrap();
    }
    results.push_str("</div></section>\n");

    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&folder).expect("could not create the target folder");
    let page = include_str!("report.html").replace("<!-- RESULTS -->", &results);
    std::fs::write(folder.join("screenshot-report.html"), page)
        .expect("could not write the report");
}

/// Base64 turns bytes into plain letters, so a picture can be part of a web page.
fn as_base64_png(picture: &RgbaImage) -> String {
    let mut png = Cursor::new(Vec::new());
    picture
        .write_to(&mut png, ImageFormat::Png)
        .expect("could not write the PNG");
    BASE64_STANDARD.encode(png.into_inner())
}
