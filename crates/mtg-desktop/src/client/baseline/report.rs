use super::frames::HIDDEN;
use eframe::egui::{Key, Pos2, Rect, Shape, Vec2};
use egui_kittest::{Harness, kittest::NodeT};
use serde_json::{Value, json};
use std::path::Path;

fn painted(shape: &Shape, clip: Rect, output: &mut Vec<Value>) {
    match shape {
        Shape::Vec(group) => {
            for child in group {
                painted(child, clip, output);
            }
        }
        Shape::Text(run) => {
            let text = run.galley.text();
            assert!(!text.contains(HIDDEN), "private name in paint");
            let bounds = run.visual_bounding_rect();
            if clip.intersects(bounds) {
                output.push(json!({"text": text, "clipped": !clip.contains_rect(bounds)}));
            }
        }
        _ => (),
    }
}

pub fn inspect<T>(h: &mut Harness<'_, T>, name: &str, size: [f32; 2], dir: Option<&Path>) {
    let viewport = Rect::from_min_size(Pos2::ZERO, Vec2::from(size));
    let mut paint = vec![];
    for shape in &h.output().shapes {
        painted(
            &shape.shape,
            viewport.intersect(shape.clip_rect),
            &mut paint,
        );
    }
    assert!(!paint.is_empty(), "blank screen {name}");
    let mut nodes = vec![];
    for node in h.root().children_recursive() {
        let n = node.accesskit_node();
        assert!(
            !format!("{:?}", n.data()).contains(HIDDEN),
            "private name in AccessKit on {name}"
        );
        if n.has_label() || n.has_value() || n.has_description() {
            nodes.push(json!({
                "role": format!("{:?}", n.role()), "label": n.label(), "value": n.value(),
                "description": n.description(), "disabled": n.is_disabled(),
                "hidden": n.is_hidden(), "bounds": n.bounding_box().map(|b| [b.x0, b.y0, b.x1, b.y1]),
            }));
        }
    }
    assert!(!nodes.is_empty(), "missing accessibility tree on {name}");
    let Some(dir) = dir else { return };
    let image = h.render().expect("offscreen renderer");
    assert_eq!(image.dimensions(), (size[0] as u32, size[1] as u32));
    image.save(dir.join(format!("{name}.png"))).unwrap();

    // Measure egui Tab traversal independently of the tree ordering.
    let mut seen = Vec::new();
    let mut focus = Vec::new();
    for _ in 0..=nodes.len() {
        h.key_press(Key::Tab);
        h.run_steps(3);
        let Some(node) = h.root().children_recursive().find(|node| node.is_focused()) else {
            break;
        };
        let n = node.accesskit_node();
        if seen.contains(&n.id()) {
            break;
        }
        seen.push(n.id());
        focus.push(json!({
            "role": format!("{:?}", n.role()), "label": n.label().or_else(|| n.value()),
            "in_viewport": viewport.contains_rect(node.rect()),
        }));
    }
    let report = json!({"case": name, "paint": paint, "accessibility": nodes, "tab_order": focus});
    assert!(!report.to_string().contains(HIDDEN));
    std::fs::write(
        dir.join(format!("{name}.json")),
        serde_json::to_vec_pretty(&report).unwrap(),
    )
    .unwrap();
}
