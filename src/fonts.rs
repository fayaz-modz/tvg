use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub fn font_cache_dir() -> PathBuf {
    let base = dirs_next::cache_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("tvg")
        .join("fonts");
    std::fs::create_dir_all(&base).ok();
    base
}

static GOOGLE_FONTS: &[(&str, &str)] = &[
    ("inter",               "Inter"),
    ("roboto",              "Roboto"),
    ("open sans",           "Open+Sans"),
    ("lato",                "Lato"),
    ("montserrat",          "Montserrat"),
    ("oswald",              "Oswald"),
    ("source sans pro",     "Source+Sans+Pro"),
    ("raleway",             "Raleway"),
    ("poppins",             "Poppins"),
    ("ubuntu",              "Ubuntu"),
    ("merriweather",        "Merriweather"),
    ("playfair display",    "Playfair+Display"),
    ("noto sans",           "Noto+Sans"),
    ("noto serif",          "Noto+Serif"),
    ("fira sans",           "Fira+Sans"),
    ("fira code",           "Fira+Code"),
    ("nunito",              "Nunito"),
    ("quicksand",           "Quicksand"),
    ("josefin sans",        "Josefin+Sans"),
    ("dancing script",      "Dancing+Script"),
    ("pacifico",            "Pacifico"),
    ("inconsolata",         "Inconsolata"),
    ("source code pro",     "Source+Code+Pro"),
    ("crimson text",        "Crimson+Text"),
    ("libre baskerville",   "Libre+Baskerville"),
    ("pt sans",             "PT+Sans"),
    ("pt serif",            "PT+Serif"),
    ("work sans",           "Work+Sans"),
    ("cabin",               "Cabin"),
    ("karla",               "Karla"),
    ("dm sans",             "DM+Sans"),
    ("space grotesk",       "Space+Grotesk"),
    ("space mono",          "Space+Mono"),
    ("jetbrains mono",      "JetBrains+Mono"),
];

/// Map common desktop fonts that aren't available on Linux to close Google Fonts equivalents.
/// (lowercase original → Google Fonts slug)
static DESKTOP_TO_GOOGLE: &[(&str, &str)] = &[
    ("georgia",             "Libre+Baskerville"),
    ("consolas",            "Source+Code+Pro"),
    ("courier new",         "Source+Code+Pro"),
    ("courier",             "Source+Code+Pro"),
    ("times new roman",     "PT+Serif"),
    ("times",               "PT+Serif"),
    ("arial",               "Open+Sans"),
    ("helvetica",           "Open+Sans"),
    ("verdana",             "Open+Sans"),
    ("tahoma",              "Open+Sans"),
    ("trebuchet ms",        "Raleway"),
    ("impact",              "Oswald"),
    ("lucida console",      "Source+Code+Pro"),
    ("lucida sans",         "Open+Sans"),
    ("palatino",            "Libre+Baskerville"),
    ("palatino linotype",   "Libre+Baskerville"),
    ("book antiqua",        "Libre+Baskerville"),
    ("garamond",            "EB+Garamond"),
    ("cambria",             "Merriweather"),
    ("calibri",             "Open+Sans"),
    ("segoe ui",            "Inter"),
    ("comic sans ms",       "Nunito"),
    ("century gothic",      "Poppins"),
    ("menlo",               "Source+Code+Pro"),
    ("monaco",              "Source+Code+Pro"),
    ("sf mono",             "Source+Code+Pro"),
];

fn resolve_font_slug(family: &str) -> Option<&'static str> {
    let lower = family.to_lowercase();
    // Direct Google Font match
    for (key, slug) in GOOGLE_FONTS {
        if lower == *key {
            return Some(slug);
        }
    }
    // Desktop font → Google equivalent
    for (key, slug) in DESKTOP_TO_GOOGLE {
        if lower == *key {
            return Some(slug);
        }
    }
    None
}

pub fn extract_font_families(svg: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut families = Vec::new();

    let mut rest = svg;
    while let Some(pos) = rest.find("font-family=\"") {
        let after = &rest[pos + "font-family=\"".len()..];
        let end = after.find('"').unwrap_or(after.len());
        let value = &after[..end];
        for part in value.split(',') {
            let name = part.trim().trim_matches('\'').trim_matches('"').to_string();
            let lower = name.to_lowercase();
            if !lower.is_empty()
                && !lower.contains("serif")
                && !lower.contains("sans-serif")
                && !lower.contains("monospace")
                && !lower.contains("cursive")
                && !lower.contains("fantasy")
                && seen.insert(lower)
            {
                families.push(name);
            }
        }
        rest = &rest[pos + 1..];
    }
    families
}

/// Download a Google Font and return (@font-face CSS aliased to `alias_family`, ttf paths).
/// The CSS rules use `font-family: "alias_family"` so that existing SVG references resolve
/// to the downloaded font in both browsers and resvg.
fn download_google_font(slug: &str, alias_family: &str, cache_dir: &Path) -> Option<(String, Vec<PathBuf>)> {
    let url = format!(
        "https://fonts.googleapis.com/css2?family={slug}:ital,wght@0,100;0,300;0,400;0,500;0,700;0,900;1,100;1,300;1,400;1,500;1,700;1,900&display=swap"
    );

    let css = ureq::get(&url)
        .header("User-Agent", "Mozilla/5.0 (compatible; tvg-font-downloader/1.0)")
        .call()
        .ok()?
        .body_mut()
        .read_to_string()
        .ok()?;

    let mut ttf_paths = Vec::new();

    // Rewrite the CSS: download each font URL to local cache, patch the src,
    // and replace the Google family name with our alias so it overrides the
    // original font-family in the SVG.
    let google_family = slug.replace('+', " ");
    let mut patched_css = String::new();
    let mut rest = css.as_str();

    while let Some(src_pos) = rest.find("url(") {
        patched_css.push_str(&rest[..src_pos]);
        let after = &rest[src_pos + 4..];
        let end = after.find(')').unwrap_or(after.len());
        let font_url = after[..end].trim_matches('\'').trim_matches('"');

        if let Some(path) = download_binary(font_url, cache_dir) {
            let path_str = path.to_string_lossy().replace('\\', "/");
            patched_css.push_str(&format!("url('file://{}')", path_str));
            ttf_paths.push(path);
        } else {
            patched_css.push_str(&format!("url({})", font_url));
        }
        rest = &after[end + 1..];
    }
    patched_css.push_str(rest);

    // Replace the Google Font family name with the alias so it overrides
    if alias_family.to_lowercase() != google_family.to_lowercase() {
        patched_css = patched_css.replace(&google_family, alias_family);
    }

    Some((patched_css, ttf_paths))
}

fn download_binary(url: &str, cache_dir: &Path) -> Option<PathBuf> {
    let filename = url.split('/').last()?.split('?').next()?;
    let dest = cache_dir.join(filename);
    if dest.exists() {
        return Some(dest);
    }

    let mut resp = ureq::get(url)
        .header("User-Agent", "Mozilla/5.0 (compatible; tvg-font-downloader/1.0)")
        .call()
        .ok()?;

    let mut buf = Vec::new();
    use std::io::Read;
    resp.body_mut().as_reader().read_to_end(&mut buf).ok()?;
    std::fs::write(&dest, &buf).ok()?;
    eprintln!("  Downloaded font: {}", dest.display());
    Some(dest)
}

pub fn ensure_fonts(svg: &str, download: bool) -> (String, Vec<PathBuf>) {
    let cache_dir = font_cache_dir();
    let families = extract_font_families(svg);

    let mut style_block = String::new();
    let mut font_paths: Vec<PathBuf> = Vec::new();
    let mut downloaded = HashSet::new();

    if download {
        for family in &families {
            if let Some(slug) = resolve_font_slug(family) {
                if downloaded.insert(slug) {
                    eprintln!("Resolving font '{}' -> Google Fonts '{}'", family, slug.replace('+', " "));
                    if let Some((css, paths)) = download_google_font(slug, family, &cache_dir) {
                        style_block.push_str(&css);
                        style_block.push('\n');
                        font_paths.extend(paths);
                    }
                }
            }
        }
    }

    // Pick up any previously cached font files
    if let Ok(entries) = std::fs::read_dir(&cache_dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().and_then(|e| e.to_str())
                .map(|e| matches!(e.to_lowercase().as_str(), "ttf" | "otf" | "woff2" | "woff"))
                .unwrap_or(false)
            {
                if !font_paths.contains(&p) {
                    font_paths.push(p);
                }
            }
        }
    }

    (style_block, font_paths)
}
