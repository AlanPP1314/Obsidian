//! Minimal SVG scatter renderer.
//!
//! PDF/PNG output is not wired yet; SVG keeps the export path usable without a
//! rasterizer dependency.

use std::path::Path;

use ft_viz::{AnnotationKind, ChartSpec, DataView};

use crate::ExportError;

const WIDTH: f64 = 900.0;
const HEIGHT: f64 = 520.0;
const MARGIN_LEFT: f64 = 64.0;
const MARGIN_RIGHT: f64 = 32.0;
const MARGIN_TOP: f64 = 44.0;
const MARGIN_BOTTOM: f64 = 52.0;

pub fn write_scatter_svg(
    path: impl AsRef<Path>,
    spec: &ChartSpec,
    view: &DataView,
) -> Result<(), ExportError> {
    let xs = view
        .numeric("x")
        .ok_or_else(|| ExportError::Viz(ft_viz::VizError::Renderer("missing x column".into())))?;
    let ys = view.numeric("value").ok_or_else(|| {
        ExportError::Viz(ft_viz::VizError::Renderer("missing value column".into()))
    })?;
    let labels = view.label("result");
    let n = xs.len().min(ys.len());
    let points: Vec<(f64, f64)> = (0..n)
        .filter_map(|i| {
            let (x, y) = (xs[i], ys[i]);
            (x.is_finite() && y.is_finite()).then_some((x, y))
        })
        .collect();
    if points.is_empty() {
        return Err(ExportError::Message("no finite points to export".into()));
    }

    let (mut xmin, mut xmax) = (f64::INFINITY, f64::NEG_INFINITY);
    let (mut ymin, mut ymax) = (f64::INFINITY, f64::NEG_INFINITY);
    for (x, y) in &points {
        xmin = xmin.min(*x);
        xmax = xmax.max(*x);
        ymin = ymin.min(*y);
        ymax = ymax.max(*y);
    }
    for annotation in &spec.annotations {
        ymin = ymin.min(annotation.value);
        ymax = ymax.max(annotation.value);
    }
    let pad_x = ((xmax - xmin) * 0.04).max(1e-9);
    let pad_y = ((ymax - ymin) * 0.06).max(1e-9);
    let (xmin, xmax) = (xmin - pad_x, xmax + pad_x);
    let (ymin, ymax) = (ymin - pad_y, ymax + pad_y);

    let plot_w = WIDTH - MARGIN_LEFT - MARGIN_RIGHT;
    let plot_h = HEIGHT - MARGIN_TOP - MARGIN_BOTTOM;
    let sx = |x: f64| MARGIN_LEFT + (x - xmin) / (xmax - xmin) * plot_w;
    let sy = |y: f64| MARGIN_TOP + (ymax - y) / (ymax - ymin) * plot_h;

    let mut svg = String::new();
    svg.push_str(&format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{WIDTH}" height="{HEIGHT}" viewBox="0 0 {WIDTH} {HEIGHT}">"##
    ));
    svg.push_str(r##"<rect width="100%" height="100%" fill="#181a1e"/>"##);
    svg.push_str(&format!(
        r##"<text x="{}" y="26" fill="#e6e6e6" font-family="Microsoft YaHei, sans-serif" font-size="16">{}</text>"##,
        MARGIN_LEFT,
        xml_escape(&spec.title)
    ));

    let frame = format!(
        r##"<rect x="{MARGIN_LEFT}" y="{MARGIN_TOP}" width="{plot_w}" height="{plot_h}" fill="none" stroke="#3a3f47"/>"##
    );
    svg.push_str(&frame);

    for annotation in &spec.annotations {
        if matches!(
            annotation.kind,
            AnnotationKind::LowerLimit
                | AnnotationKind::UpperLimit
                | AnnotationKind::Mean
                | AnnotationKind::ThreeSigma
                | AnnotationKind::Custom
        ) {
            let y = sy(annotation.value);
            svg.push_str(&format!(
                r##"<line x1="{MARGIN_LEFT}" y1="{y}" x2="{}" y2="{y}" stroke="#e0b83c" stroke-dasharray="6 4"/>"##,
                MARGIN_LEFT + plot_w
            ));
            svg.push_str(&format!(
                r##"<text x="{}" y="{}" fill="#e0b83c" font-family="Microsoft YaHei, sans-serif" font-size="11">{}</text>"##,
                MARGIN_LEFT + 6.0,
                y - 4.0,
                xml_escape(&annotation.label)
            ));
        }
    }

    for (i, (x, y)) in points.iter().enumerate() {
        let pass = labels
            .and_then(|l| l.get(i))
            .map(|label| {
                matches!(
                    label.trim().to_ascii_lowercase().as_str(),
                    "pass" | "p" | "ok" | "true" | "1" | "yes"
                )
            })
            .unwrap_or(true);
        let color = if pass { "#00b450" } else { "#dc3c3c" };
        svg.push_str(&format!(
            r##"<circle cx="{}" cy="{}" r="2.4" fill="{color}"/>"##,
            sx(*x),
            sy(*y)
        ));
    }

    svg.push_str(&format!(
        r##"<text x="{}" y="{}" fill="#a8adb5" font-family="sans-serif" font-size="11">{:.4}</text>"##,
        MARGIN_LEFT,
        HEIGHT - 18.0,
        xmin
    ));
    svg.push_str(&format!(
        r##"<text x="{}" y="{}" fill="#a8adb5" font-family="sans-serif" font-size="11" text-anchor="end">{:.4}</text>"##,
        MARGIN_LEFT + plot_w,
        HEIGHT - 18.0,
        xmax
    ));
    svg.push_str("</svg>");

    std::fs::write(path, svg)?;
    Ok(())
}

fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;
    use ft_api::{DatasetId, SelectionId};

    #[test]
    fn renders_scatter_svg() {
        let mut view = DataView {
            n_rows: 3,
            ..Default::default()
        };
        view.columns.insert("x".into(), vec![0.0, 1.0, 2.0]);
        view.columns.insert("value".into(), vec![1.0, 2.0, 3.0]);
        view.labels.insert(
            "result".into(),
            vec!["Pass".into(), "Fail".into(), "Pass".into()],
        );
        let mut spec = ChartSpec::scatter(DatasetId(1), SelectionId(1));
        spec.title = "T&C <check>".into();
        let path = std::env::temp_dir().join(format!("ft-export-svg-{}.svg", std::process::id()));
        write_scatter_svg(&path, &spec, &view).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.starts_with("<svg"));
        assert_eq!(text.matches("<circle").count(), 3);
        assert!(text.contains("T&amp;C &lt;check&gt;"));
        let _ = std::fs::remove_file(path);
    }
}
