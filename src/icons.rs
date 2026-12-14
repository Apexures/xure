use windows::Win32::Graphics::Direct2D::Common::{
    D2D1_COLOR_F, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_BEGIN_HOLLOW, D2D1_FIGURE_END_CLOSED,
    D2D1_FIGURE_END_OPEN, D2D_POINT_2F, D2D_SIZE_F,
};
use windows::Win32::Graphics::Direct2D::{
    ID2D1Factory, D2D1_ARC_SEGMENT, D2D1_ARC_SIZE_LARGE, D2D1_ARC_SIZE_SMALL,
    D2D1_CAP_STYLE_ROUND, D2D1_LINE_JOIN_ROUND, D2D1_STROKE_STYLE_PROPERTIES,
    D2D1_SWEEP_DIRECTION_CLOCKWISE,
};

use crate::render::D2DRenderer;

/// Bespoke crisp vector icons drawn with uniform Direct2D stroke geometry (zero Unicode/emoji hacks).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Music,
    Widgets,
    CheckCircle,
    Tray,
    Sparkles,
    Sliders,
    Settings,
    Pin,
    PinFilled,
    Play,
    Pause,
    Prev,
    Next,
    Volume,
    VolumeMuted,
    Sun,
    Wifi,
    Bluetooth,
    Lock,
    Moon,
    Scissors,
    Eyedropper,
    ScanText,
    Globe,
    Close,
    ChevronLeft,
    ChevronRight,
    Refresh,
    Folder,
    Palette,
    Coffee,
    Camera,
    QrCode,
    Bolt,
    WaterDrop,
    Archive,
}

fn rounded_stroke(r: &D2DRenderer) -> Option<windows::Win32::Graphics::Direct2D::ID2D1StrokeStyle> {
    let props = D2D1_STROKE_STYLE_PROPERTIES {
        startCap: D2D1_CAP_STYLE_ROUND,
        endCap: D2D1_CAP_STYLE_ROUND,
        lineJoin: D2D1_LINE_JOIN_ROUND,
        ..Default::default()
    };
    unsafe { ID2D1Factory::CreateStrokeStyle(&r.d2d_factory, &props, None).ok() }
}

fn draw_poly(
    r: &D2DRenderer,
    pts: &[(f32, f32)],
    closed: bool,
    filled: bool,
    stroke_w: f32,
    color: D2D1_COLOR_F,
) {
    if pts.len() < 2 {
        return;
    }
    unsafe {
        let Ok(geo) = r.d2d_factory.CreatePathGeometry() else { return };
        let Ok(sink) = geo.Open() else { return };
        sink.BeginFigure(
            D2D_POINT_2F { x: pts[0].0, y: pts[0].1 },
            if filled { D2D1_FIGURE_BEGIN_FILLED } else { D2D1_FIGURE_BEGIN_HOLLOW },
        );
        for &(x, y) in &pts[1..] {
            sink.AddLine(D2D_POINT_2F { x, y });
        }
        sink.EndFigure(if closed { D2D1_FIGURE_END_CLOSED } else { D2D1_FIGURE_END_OPEN });
        let _ = sink.Close();
        let Some(br) = r.solid_brush(color) else { return };
        if filled {
            r.ctx.FillGeometry(&geo, &br, None);
        } else {
            let st = rounded_stroke(r);
            r.ctx.DrawGeometry(&geo, &br, stroke_w, st.as_ref());
        }
    }
}

fn draw_arc(
    r: &D2DRenderer,
    cx: f32,
    cy: f32,
    rad: f32,
    start_deg: f32,
    end_deg: f32,
    stroke_w: f32,
    color: D2D1_COLOR_F,
) {
    unsafe {
        let s = start_deg.to_radians();
        let e = end_deg.to_radians();
        let Ok(geo) = r.d2d_factory.CreatePathGeometry() else { return };
        let Ok(sink) = geo.Open() else { return };
        sink.BeginFigure(
            D2D_POINT_2F { x: cx + rad * s.cos(), y: cy + rad * s.sin() },
            D2D1_FIGURE_BEGIN_HOLLOW,
        );
        sink.AddArc(&D2D1_ARC_SEGMENT {
            point: D2D_POINT_2F { x: cx + rad * e.cos(), y: cy + rad * e.sin() },
            size: D2D_SIZE_F { width: rad, height: rad },
            rotationAngle: 0.0,
            sweepDirection: D2D1_SWEEP_DIRECTION_CLOCKWISE,
            arcSize: if (end_deg - start_deg).abs() > 180.0 {
                D2D1_ARC_SIZE_LARGE
            } else {
                D2D1_ARC_SIZE_SMALL
            },
        });
        sink.EndFigure(D2D1_FIGURE_END_OPEN);
        let _ = sink.Close();
        if let Some(br) = r.solid_brush(color) {
            let st = rounded_stroke(r);
            r.ctx.DrawGeometry(&geo, &br, stroke_w, st.as_ref());
        }
    }
}

pub fn draw_icon(r: &D2DRenderer, icon: Icon, cx: f32, cy: f32, size: f32, color: D2D1_COLOR_F) {
    let s = size * 0.5;
    let sw = (size * 0.115).clamp(1.25, 2.2);

    match icon {
        Icon::Music => {
            draw_poly(r, &[(cx - s * 0.3, cy + s * 0.45), (cx - s * 0.3, cy - s * 0.55), (cx + s * 0.65, cy - s * 0.72), (cx + s * 0.65, cy + s * 0.25)], false, false, sw, color);
            r.fill_circle(cx - s * 0.52, cy + s * 0.48, s * 0.27, color);
            r.fill_circle(cx + s * 0.42, cy + s * 0.28, s * 0.27, color);
        }
        Icon::Widgets => {
            let g = s * 0.16;
            let b = s * 0.62;
            r.fill_rounded_rect(cx - g - b, cy - g - b, b, b, 2.2, color);
            r.fill_rounded_rect(cx + g, cy - g - b, b, b, 2.2, color);
            r.fill_rounded_rect(cx - g - b, cy + g, b, b, 2.2, color);
            r.stroke_rounded_rect(cx + g, cy + g, b, b, 2.2, sw, color);
        }
        Icon::CheckCircle => {
            r.stroke_circle(cx, cy, s * 0.82, sw, color);
            draw_poly(r, &[(cx - s * 0.36, cy + s * 0.02), (cx - s * 0.08, cy + s * 0.32), (cx + s * 0.42, cy - s * 0.28)], false, false, sw, color);
        }
        Icon::Tray => {
            r.stroke_rounded_rect(cx - s * 0.84, cy - s * 0.66, s * 1.68, s * 1.32, 2.2, sw, color);
            draw_poly(r, &[(cx - s * 0.84, cy + s * 0.06), (cx - s * 0.34, cy + s * 0.06), (cx - s * 0.22, cy + s * 0.34), (cx + s * 0.22, cy + s * 0.34), (cx + s * 0.34, cy + s * 0.06), (cx + s * 0.84, cy + s * 0.06)], false, false, sw, color);
        }
        Icon::Sparkles => {
            draw_poly(
                r,
                &[
                    (cx, cy - s * 0.88),
                    (cx + s * 0.22, cy - s * 0.22),
                    (cx + s * 0.88, cy),
                    (cx + s * 0.22, cy + s * 0.22),
                    (cx, cy + s * 0.88),
                    (cx - s * 0.22, cy + s * 0.22),
                    (cx - s * 0.88, cy),
                    (cx - s * 0.22, cy - s * 0.22),
                ],
                true,
                true,
                sw,
                color,
            );
        }
        Icon::Sliders => {
            r.draw_line(cx - s * 0.8, cy - s * 0.42, cx + s * 0.8, cy - s * 0.42, sw, color);
            r.fill_circle(cx - s * 0.28, cy - s * 0.42, s * 0.24, color);
            r.draw_line(cx - s * 0.8, cy + s * 0.42, cx + s * 0.8, cy + s * 0.42, sw, color);
            r.fill_circle(cx + s * 0.32, cy + s * 0.42, s * 0.24, color);
        }
        Icon::Settings => {
            r.stroke_circle(cx, cy, s * 0.38, sw, color);
            r.stroke_circle(cx, cy, s * 0.72, sw, color);
            for i in 0..8 {
                let a = (i as f32) * std::f32::consts::FRAC_PI_4;
                r.draw_line(
                    cx + a.cos() * s * 0.68,
                    cy + a.sin() * s * 0.68,
                    cx + a.cos() * s * 0.96,
                    cy + a.sin() * s * 0.96,
                    sw,
                    color,
                );
            }
        }
        Icon::Pin | Icon::PinFilled => {
            let filled = matches!(icon, Icon::PinFilled);
            draw_poly(
                r,
                &[
                    (cx - s * 0.42, cy - s * 0.72),
                    (cx + s * 0.42, cy - s * 0.72),
                    (cx + s * 0.28, cy - s * 0.05),
                    (cx + s * 0.56, cy + s * 0.22),
                    (cx - s * 0.56, cy + s * 0.22),
                    (cx - s * 0.28, cy - s * 0.05),
                ],
                true,
                filled,
                sw,
                color,
            );
            r.draw_line(cx, cy + s * 0.24, cx, cy + s * 0.85, sw, color);
        }
        Icon::Play => {
            draw_poly(
                r,
                &[(cx - s * 0.42, cy - s * 0.68), (cx + s * 0.68, cy), (cx - s * 0.42, cy + s * 0.68)],
                true,
                true,
                sw,
                color,
            );
        }
        Icon::Pause => {
            r.fill_rounded_rect(cx - s * 0.52, cy - s * 0.65, s * 0.36, s * 1.3, 2.0, color);
            r.fill_rounded_rect(cx + s * 0.16, cy - s * 0.65, s * 0.36, s * 1.3, 2.0, color);
        }
        Icon::Prev => {
            r.fill_rounded_rect(cx - s * 0.68, cy - s * 0.56, s * 0.22, s * 1.12, 1.2, color);
            draw_poly(
                r,
                &[(cx + s * 0.62, cy - s * 0.58), (cx - s * 0.32, cy), (cx + s * 0.62, cy + s * 0.58)],
                true,
                true,
                sw,
                color,
            );
        }
        Icon::Next => {
            r.fill_rounded_rect(cx + s * 0.46, cy - s * 0.56, s * 0.22, s * 1.12, 1.2, color);
            draw_poly(
                r,
                &[(cx - s * 0.62, cy - s * 0.58), (cx + s * 0.32, cy), (cx - s * 0.62, cy + s * 0.58)],
                true,
                true,
                sw,
                color,
            );
        }
        Icon::Volume => {
            draw_poly(
                r,
                &[
                    (cx - s * 0.78, cy - s * 0.28),
                    (cx - s * 0.36, cy - s * 0.28),
                    (cx + s * 0.08, cy - s * 0.66),
                    (cx + s * 0.08, cy + s * 0.66),
                    (cx - s * 0.36, cy + s * 0.28),
                    (cx - s * 0.78, cy + s * 0.28),
                ],
                true,
                true,
                sw,
                color,
            );
            draw_arc(r, cx + s * 0.08, cy, s * 0.42, -48.0, 48.0, sw, color);
            draw_arc(r, cx + s * 0.08, cy, s * 0.74, -52.0, 52.0, sw, color);
        }
        Icon::VolumeMuted => {
            draw_poly(
                r,
                &[
                    (cx - s * 0.78, cy - s * 0.28),
                    (cx - s * 0.36, cy - s * 0.28),
                    (cx + s * 0.08, cy - s * 0.66),
                    (cx + s * 0.08, cy + s * 0.66),
                    (cx - s * 0.36, cy + s * 0.28),
                    (cx - s * 0.78, cy + s * 0.28),
                ],
                true,
                true,
                sw,
                color,
            );
            r.draw_line(cx + s * 0.32, cy - s * 0.28, cx + s * 0.82, cy + s * 0.28, sw, color);
            r.draw_line(cx + s * 0.82, cy - s * 0.28, cx + s * 0.32, cy + s * 0.28, sw, color);
        }
        Icon::Sun => {
            r.fill_circle(cx, cy, s * 0.38, color);
            for i in 0..8 {
                let a = (i as f32) * std::f32::consts::FRAC_PI_4;
                r.draw_line(cx + a.cos() * s * 0.58, cy + a.sin() * s * 0.58, cx + a.cos() * s * 0.88, cy + a.sin() * s * 0.88, sw, color);
            }
        }
        Icon::Wifi => {
            r.fill_circle(cx, cy + s * 0.55, s * 0.14, color);
            draw_arc(r, cx, cy + s * 0.55, s * 0.46, -135.0, -45.0, sw, color);
            draw_arc(r, cx, cy + s * 0.55, s * 0.82, -135.0, -45.0, sw, color);
            draw_arc(r, cx, cy + s * 0.55, s * 1.18, -135.0, -45.0, sw, color);
        }
        Icon::Bluetooth => {
            draw_poly(
                r,
                &[
                    (cx - s * 0.35, cy - s * 0.38),
                    (cx + s * 0.42, cy + s * 0.36),
                    (cx, cy + s * 0.78),
                    (cx, cy - s * 0.78),
                    (cx + s * 0.42, cy - s * 0.36),
                    (cx - s * 0.35, cy + s * 0.38),
                ],
                false,
                false,
                sw,
                color,
            );
        }
        Icon::Lock => {
            r.stroke_rounded_rect(cx - s * 0.56, cy - s * 0.1, s * 1.12, s * 0.86, 2.5, sw, color);
            draw_arc(r, cx, cy - s * 0.14, s * 0.34, -180.0, 0.0, sw, color);
            r.fill_circle(cx, cy + s * 0.32, s * 0.12, color);
        }
        Icon::Moon => {
            // Crisp closed crescent moon silhouette
            draw_arc(r, cx - s * 0.06, cy, s * 0.72, 25.0, 265.0, sw, color);
            draw_arc(r, cx + s * 0.34, cy - s * 0.24, s * 0.56, 86.0, 205.0, sw, color);
        }
        Icon::Scissors => {
            r.stroke_circle(cx - s * 0.46, cy + s * 0.46, s * 0.26, sw, color);
            r.stroke_circle(cx + s * 0.46, cy + s * 0.46, s * 0.26, sw, color);
            r.draw_line(cx - s * 0.32, cy + s * 0.24, cx + s * 0.58, cy - s * 0.68, sw, color);
            r.draw_line(cx + s * 0.32, cy + s * 0.24, cx - s * 0.58, cy - s * 0.68, sw, color);
        }
        Icon::Eyedropper => {
            r.draw_line(cx - s * 0.62, cy + s * 0.62, cx + s * 0.38, cy - s * 0.38, sw * 1.3, color);
            r.fill_circle(cx + s * 0.46, cy - s * 0.46, s * 0.30, color);
            r.draw_line(cx - s * 0.08, cy - s * 0.42, cx + s * 0.42, cy + s * 0.08, sw, color);
        }
        Icon::ScanText => {
            // 4 scanner brackets + text lines
            let b = s * 0.76;
            let k = s * 0.36;
            draw_poly(r, &[(cx - b, cy - b + k), (cx - b, cy - b), (cx - b + k, cy - b)], false, false, sw, color);
            draw_poly(r, &[(cx + b - k, cy - b), (cx + b, cy - b), (cx + b, cy - b + k)], false, false, sw, color);
            draw_poly(r, &[(cx - b, cy + b - k), (cx - b, cy + b), (cx - b + k, cy + b)], false, false, sw, color);
            draw_poly(r, &[(cx + b - k, cy + b), (cx + b, cy + b), (cx + b, cy + b - k)], false, false, sw, color);
            r.draw_line(cx - s * 0.38, cy - s * 0.16, cx + s * 0.38, cy - s * 0.16, sw, color);
            r.draw_line(cx - s * 0.38, cy + s * 0.18, cx + s * 0.18, cy + s * 0.18, sw, color);
        }
        Icon::Globe => {
            r.stroke_circle(cx, cy, s * 0.78, sw, color);
            r.draw_line(cx - s * 0.78, cy, cx + s * 0.78, cy, sw, color);
            r.draw_line(cx, cy - s * 0.78, cx, cy + s * 0.78, sw, color);
        }
        Icon::Close => {
            let k = s * 0.52;
            r.draw_line(cx - k, cy - k, cx + k, cy + k, sw, color);
            r.draw_line(cx + k, cy - k, cx - k, cy + k, sw, color);
        }
        Icon::ChevronLeft => {
            draw_poly(r, &[(cx + s * 0.26, cy - s * 0.52), (cx - s * 0.28, cy), (cx + s * 0.26, cy + s * 0.52)], false, false, sw, color);
        }
        Icon::ChevronRight => {
            draw_poly(r, &[(cx - s * 0.26, cy - s * 0.52), (cx + s * 0.28, cy), (cx - s * 0.26, cy + s * 0.52)], false, false, sw, color);
        }
        Icon::Refresh => {
            draw_arc(r, cx, cy, s * 0.64, -30.0, 245.0, sw, color);
            draw_poly(r, &[(cx + s * 0.58, cy - s * 0.72), (cx + s * 0.56, cy - s * 0.28), (cx + s * 0.14, cy - s * 0.32)], false, false, sw, color);
        }
        Icon::Folder => {
            draw_poly(
                r,
                &[
                    (cx - s * 0.78, cy - s * 0.56),
                    (cx - s * 0.18, cy - s * 0.56),
                    (cx + s * 0.02, cy - s * 0.34),
                    (cx + s * 0.78, cy - s * 0.34),
                    (cx + s * 0.78, cy + s * 0.62),
                    (cx - s * 0.78, cy + s * 0.62),
                ],
                true,
                false,
                sw,
                color,
            );
        }
        Icon::Palette => {
            // Iconic 3-circle color swatch triad (Apple Appearance style)
            let rad = s * 0.42;
            r.stroke_circle(cx, cy - s * 0.30, rad, sw, color);
            r.stroke_circle(cx - s * 0.32, cy + s * 0.24, rad, sw, color);
            r.stroke_circle(cx + s * 0.32, cy + s * 0.24, rad, sw, color);
        }
        Icon::Coffee => {
            // Clean Caffeine / Keep-Awake cup outline + handle + subtle steam
            r.stroke_rounded_rect(cx - s * 0.68, cy - s * 0.22, s * 1.12, s * 0.92, 3.0, sw, color);
            draw_arc(r, cx + s * 0.44, cy + s * 0.18, s * 0.28, -90.0, 90.0, sw, color);
            r.draw_line(cx - s * 0.30, cy - s * 0.46, cx - s * 0.30, cy - s * 0.72, sw, color);
            r.draw_line(cx + s * 0.08, cy - s * 0.46, cx + s * 0.08, cy - s * 0.72, sw, color);
        }
        Icon::Camera => {
            r.stroke_rounded_rect(cx - s * 0.82, cy - s * 0.44, s * 1.64, s * 1.16, 2.8, sw, color);
            draw_poly(
                r,
                &[(cx - s * 0.36, cy - s * 0.44), (cx - s * 0.22, cy - s * 0.70), (cx + s * 0.22, cy - s * 0.70), (cx + s * 0.36, cy - s * 0.44)],
                false,
                false,
                sw,
                color,
            );
            r.stroke_circle(cx, cy + s * 0.14, s * 0.34, sw, color);
        }
        Icon::QrCode => {
            let b = s * 0.62;
            r.stroke_rounded_rect(cx - s * 0.78, cy - s * 0.78, b, b, 1.5, sw, color);
            r.stroke_rounded_rect(cx + s * 0.16, cy - s * 0.78, b, b, 1.5, sw, color);
            r.stroke_rounded_rect(cx - s * 0.78, cy + s * 0.16, b, b, 1.5, sw, color);
            r.fill_rounded_rect(cx + s * 0.22, cy + s * 0.22, s * 0.28, s * 0.28, 1.0, color);
            r.fill_rounded_rect(cx + s * 0.56, cy + s * 0.52, s * 0.24, s * 0.24, 1.0, color);
        }
        Icon::Bolt => {
            draw_poly(
                r,
                &[
                    (cx + s * 0.14, cy - s * 0.86),
                    (cx - s * 0.52, cy + s * 0.08),
                    (cx + s * 0.04, cy + s * 0.08),
                    (cx - s * 0.14, cy + s * 0.86),
                    (cx + s * 0.52, cy - s * 0.08),
                    (cx - s * 0.04, cy - s * 0.08),
                ],
                true,
                true,
                sw,
                color,
            );
        }
        Icon::WaterDrop => {
            draw_poly(
                r,
                &[
                    (cx, cy - s * 0.82),
                    (cx + s * 0.56, cy + s * 0.14),
                    (cx + s * 0.42, cy + s * 0.62),
                    (cx, cy + s * 0.82),
                    (cx - s * 0.42, cy + s * 0.62),
                    (cx - s * 0.56, cy + s * 0.14),
                ],
                true,
                false,
                sw,
                color,
            );
        }
        Icon::Archive => {
            r.stroke_rounded_rect(cx - s * 0.78, cy - s * 0.68, s * 1.56, s * 0.36, 1.8, sw, color);
            r.stroke_rounded_rect(cx - s * 0.66, cy - s * 0.30, s * 1.32, s * 0.98, 2.0, sw, color);
            r.draw_line(cx - s * 0.24, cy + s * 0.08, cx + s * 0.24, cy + s * 0.08, sw, color);
        }
    }
}
