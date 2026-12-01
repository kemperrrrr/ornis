//! Procedural SVG thumbnails and learn-tile gradients for the launcher
//! (port of `sceneSVG`/`LEARN_BG` from the legacy welcome flow).

/// File icon markup for recent-project rows (inner SVG, stroke-only).
pub const FILE_ICO: &str = concat!(
    "<path d=\"M6.5 3.5h7l4 4v13h-11z\"/>",
    "<path d=\"M13.5 3.5v4h4M9 12.5h6M9 15.5h6M9 18h3.5\"/>"
);

fn sphere(prefix: &str, index: usize, cx: f64, cy: f64, r: f64, color: &str) -> String {
    let id = format!("{prefix}s{index}");
    format!(
        "<defs><radialGradient id=\"{id}\" cx=\"36%\" cy=\"30%\" r=\"78%\">\
         <stop offset=\"0\" stop-color=\"#fff\" stop-opacity=\".95\"/>\
         <stop offset=\".16\" stop-color=\"{color}\"/>\
         <stop offset=\".7\" stop-color=\"{color}\"/>\
         <stop offset=\"1\" stop-color=\"#0b0b12\"/></radialGradient></defs>\
         <ellipse cx=\"{cx}\" cy=\"{}\" rx=\"{}\" ry=\"{}\" fill=\"#000\" opacity=\".38\"/>\
         <circle cx=\"{cx}\" cy=\"{cy}\" r=\"{r}\" fill=\"url(#{id})\"/>",
        cy + r * 0.96,
        r * 0.95,
        r * 0.2
    )
}

/// Isometric cube; `(x, y)` is the bottom-front corner.
fn cube(x: f64, y: f64, s: f64, color: &str) -> String {
    let h = s * 0.5;
    let w = s * 0.866;
    let top = [
        (x, y - s),
        (x + w, y - s - h),
        (x, y - s - 2.0 * h),
        (x - w, y - s - h),
    ];
    let left = [(x - w, y - s - h), (x, y - s), (x, y), (x - w, y - h)];
    let right = [(x, y - s), (x + w, y - s - h), (x + w, y - h), (x, y)];
    let pts = |face: [(f64, f64); 4]| {
        face.iter()
            .map(|(px, py)| format!("{px:.1},{py:.1}"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let (top, left, right) = (pts(top), pts(left), pts(right));
    format!(
        "<ellipse cx=\"{x}\" cy=\"{}\" rx=\"{}\" ry=\"{}\" fill=\"#000\" opacity=\".3\"/>\
         <polygon points=\"{left}\" fill=\"{color}\"/><polygon points=\"{left}\" fill=\"#000\" opacity=\".28\"/>\
         <polygon points=\"{right}\" fill=\"{color}\"/><polygon points=\"{right}\" fill=\"#000\" opacity=\".5\"/>\
         <polygon points=\"{top}\" fill=\"{color}\"/><polygon points=\"{top}\" fill=\"#fff\" opacity=\".12\"/>",
        y - h * 0.4,
        w * 1.15,
        h * 0.75
    )
}

/// Perspective grid floor from the horizon line `hy` down to y=200.
fn floor(hy: f64, color: &str, line: &str) -> String {
    let mut svg = format!(
        "<rect x=\"0\" y=\"{hy}\" width=\"320\" height=\"{}\" fill=\"{color}\"/>\
         <g stroke=\"{line}\" stroke-width=\"1\">",
        200.0 - hy
    );
    for i in -10..=10 {
        let (x1, x2) = (160 + i * 12, 160 + i * 64);
        svg.push_str(&format!(
            "<line x1=\"{x1}\" y1=\"{hy}\" x2=\"{x2}\" y2=\"200\"/>"
        ));
    }
    for k in 1..=6 {
        let y = hy + (200.0 - hy) * (f64::from(k) / 6.0).powf(1.8);
        svg.push_str(&format!(
            "<line x1=\"0\" y1=\"{y:.1}\" x2=\"320\" y2=\"{y:.1}\"/>"
        ));
    }
    svg.push_str("</g>");
    svg
}

/// Thumbnail scene for a project/template id; unknown ids get the generic
/// purple scene. `prefix` keeps gradient ids unique across the page.
pub fn scene_svg(id: &str, prefix: &str) -> String {
    let p = format!("{prefix}{id}");
    let (sky, body): ([&str; 2], String) = match id {
        "demo" => {
            let mut body = floor(128.0, "#24252c", "rgba(255,255,255,.06)");
            for (i, (color, cx)) in [
                ("#d23b3b", 70.0),
                ("#3cae4a", 115.0),
                ("#3f6fe0", 160.0),
                ("#e0b021", 205.0),
                ("#d9d9de", 250.0),
            ]
            .into_iter()
            .enumerate()
            {
                body.push_str(&sphere(&p, i, cx, 118.0, 18.0, color));
            }
            (["#2f3240", "#1b1c22"], body)
        }
        "terrain" => (
            ["#e08a5c", "#5b3a6e"],
            concat!(
                "<circle cx=\"232\" cy=\"92\" r=\"20\" fill=\"#ffd9a0\" opacity=\".9\"/>",
                "<polygon points=\"0,130 40,96 78,118 120,78 168,120 210,92 262,126 320,100 320,200 0,200\" fill=\"#3d2a52\"/>",
                "<polygon points=\"0,150 50,124 96,142 150,112 204,146 252,128 320,146 320,200 0,200\" fill=\"#2a1f3b\"/>",
                "<polygon points=\"0,172 70,154 140,170 214,150 320,168 320,200 0,200\" fill=\"#1c1628\"/>"
            )
            .to_owned(),
        ),
        "physics" => (
            ["#20403f", "#141d20"],
            floor(132.0, "#18272a", "rgba(120,255,230,.07)")
                + &cube(118.0, 182.0, 26.0, "#2fb3a0")
                + &cube(164.0, 182.0, 26.0, "#2fb3a0")
                + &cube(141.0, 141.0, 26.0, "#45d1bd")
                + &cube(214.0, 176.0, 18.0, "#e0a03a")
                + &sphere(&p, 0, 236.0, 58.0, 13.0, "#ff6b5a")
                + "<path d=\"M236 76v10M231 82l5 6 5-6\" stroke=\"#ff6b5a\" stroke-width=\"1.6\" fill=\"none\" opacity=\".5\" stroke-linecap=\"round\"/>",
        ),
        "empty" => (
            ["#2a2b33", "#17181d"],
            floor(120.0, "#202127", "rgba(255,255,255,.07)")
                + concat!(
                    "<line x1=\"160\" y1=\"150\" x2=\"200\" y2=\"150\" stroke=\"#d24b4b\" stroke-width=\"2\"/>",
                    "<line x1=\"160\" y1=\"150\" x2=\"160\" y2=\"112\" stroke=\"#57c785\" stroke-width=\"2\"/>",
                    "<line x1=\"160\" y1=\"150\" x2=\"136\" y2=\"166\" stroke=\"#5796e8\" stroke-width=\"2\"/>",
                    "<circle cx=\"160\" cy=\"150\" r=\"3\" fill=\"#fff\"/>"
                ),
        ),
        "materials" => (
            ["#2b2b38", "#15151b"],
            floor(130.0, "#1e1e26", "rgba(255,255,255,.06)")
                + &sphere(&p, 0, 92.0, 116.0, 24.0, "#c8ccd6")
                + &sphere(&p, 1, 160.0, 116.0, 24.0, "#b0563a")
                + &sphere(&p, 2, 228.0, 116.0, 24.0, "#8d97ff"),
        ),
        "character" => (
            ["#3d5a80", "#1c2433"],
            floor(128.0, "#1d2633", "rgba(160,200,255,.08)")
                + &cube(96.0, 176.0, 22.0, "#6b7b93")
                + &cube(236.0, 168.0, 16.0, "#6b7b93")
                + &format!(
                    concat!(
                        "<ellipse cx=\"160\" cy=\"166\" rx=\"18\" ry=\"5\" fill=\"#000\" opacity=\".35\"/>",
                        "<rect x=\"146\" y=\"104\" width=\"28\" height=\"62\" rx=\"14\" fill=\"#e8b04a\"/>",
                        "<rect x=\"146\" y=\"104\" width=\"28\" height=\"62\" rx=\"14\" fill=\"url(#{p}cap)\"/>",
                        "<defs><linearGradient id=\"{p}cap\" x1=\"0\" x2=\"1\">",
                        "<stop offset=\"0\" stop-color=\"#fff\" stop-opacity=\".35\"/>",
                        "<stop offset=\".5\" stop-color=\"#fff\" stop-opacity=\"0\"/>",
                        "<stop offset=\"1\" stop-color=\"#000\" stop-opacity=\".35\"/></linearGradient></defs>"
                    ),
                    p = p
                ),
        ),
        "lighting" => (
            ["#1b1d2c", "#0d0e14"],
            floor(132.0, "#14151d", "rgba(255,255,255,.04)")
                + concat!(
                    "<polygon points=\"150,0 170,0 214,170 106,170\" fill=\"#ffd27a\" opacity=\".1\"/>",
                    "<ellipse cx=\"160\" cy=\"168\" rx=\"56\" ry=\"12\" fill=\"#ffd27a\" opacity=\".14\"/>"
                )
                + &sphere(&p, 0, 160.0, 136.0, 26.0, "#e9e4da"),
        ),
        _ => (
            ["#3a2f6b", "#15131f"],
            String::from(
                "<ellipse cx=\"160\" cy=\"112\" rx=\"120\" ry=\"70\" fill=\"#7c8aff\" opacity=\".18\"/>",
            ) + &floor(136.0, "#1c1a2a", "rgba(124,138,255,.12)")
                + &sphere(&p, 0, 128.0, 112.0, 32.0, "#8d97ff")
                + &cube(206.0, 160.0, 30.0, "#c25bd6"),
        ),
    };
    format!(
        "<svg viewBox=\"0 0 320 200\" preserveAspectRatio=\"xMidYMid slice\" xmlns=\"http://www.w3.org/2000/svg\">\
         <defs><linearGradient id=\"{p}sky\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\">\
         <stop offset=\"0\" stop-color=\"{}\"/><stop offset=\"1\" stop-color=\"{}\"/></linearGradient></defs>\
         <rect width=\"320\" height=\"200\" fill=\"url(#{p}sky)\"/>{body}</svg>",
        sky[0], sky[1]
    )
}

/// Gradient pair for a learn-tile icon background.
pub fn learn_bg(id: &str) -> (&'static str, &'static str) {
    match id {
        "start" => ("#7c8aff", "#3b2f9a"),
        "editor" => ("#3fb2a6", "#185259"),
        "physics" => ("#e08a5c", "#7d3047"),
        "materials" => ("#c25bd6", "#4f2380"),
        "lighting" => ("#e0b021", "#7d4c10"),
        "scripting" => ("#5796e8", "#1e3a73"),
        _ => ("#555", "#222"),
    }
}

#[cfg(test)]
mod tests {
    use super::scene_svg;

    #[test]
    fn thumbnails_are_unique_per_prefix() {
        let a = scene_svg("demo", "a_");
        let b = scene_svg("demo", "b_");
        assert!(a.contains("id=\"a_demosky\""));
        assert!(b.contains("id=\"b_demosky\""));
        assert!(a.contains("viewBox=\"0 0 320 200\""));
    }

    #[test]
    fn unknown_ids_get_the_generic_scene() {
        let svg = scene_svg("my-project", "t_");
        assert!(svg.contains("#8d97ff"));
    }
}
