pub(crate) fn grid(s: &Session) -> PerspectiveGrid {
    PerspectiveGrid::from_doc(&s.doc().unwrap().doc).unwrap()
}

/// The anchors of path `id` in the plane coordinates of `plane` at `depth`.
pub(crate) fn plane_pts(s: &Session, id: NodeId, plane: Plane, depth: f64) -> Vec<Point> {
    let g = grid(s);
    let hi = g.homography_at(plane, depth).unwrap().inverse().unwrap();
    s.doc().unwrap().doc.node(id).unwrap().path_data().unwrap().anchors().map(|(_, _, a)| hi.apply(a.p).unwrap()).collect()
}

pub(crate) fn bounds_of(pts: &[Point]) -> Rect {
    pts.iter().skip(1).fold(Rect::from_points(pts[0], pts[0]), |r, p| r.union_pt(*p))
}

/// A group with a Transform and one member, a black 60 pt square with Extrude, drawn as its image
/// with `rendered` and as its shaded faces otherwise.
pub(crate) fn group_with_solid(d: &mut vectorz_doc::Document, rendered: bool) -> vectorz_doc::Node {
    use vectorz_color::{Color, Paint};
    use vectorz_doc::{Appearance, Effect, Node};

    let mut params = json!({"depth": 60, "position": "isometricTop"});
    if rendered {
        params["render"] = json!({"mode": "rendered", "quality": "low"});
    }
    let square = craft_geom::shapes::rectangle(Rect::new(0.0, 0.0, 60.0, 60.0));
    let mut solid = Node::path(d.alloc_id(), square, Appearance::basic(Paint::solid(Color::BLACK), Paint::None, 0.0));
    solid.appearance.effects.push(Effect { id: "threeD.extrude".into(), params, visible: true });
    let mut group = Node::group(d.alloc_id(), vec![std::sync::Arc::new(solid)]);
    group.appearance.effects.push(Effect { id: "distort.transform".into(), params: json!({"scaleH": 50, "scaleV": 50}), visible: true });
    group
}

/// `n` in a group with Offset Path.
pub(crate) fn offset_group(d: &mut vectorz_doc::Document, n: vectorz_doc::Node) -> vectorz_doc::Node {
    let mut group = vectorz_doc::Node::group(d.alloc_id(), vec![std::sync::Arc::new(n)]);
    let offset = vectorz_doc::Effect { id: "path.offsetPath".into(), params: json!({"offset": 2}), visible: true };
    group.appearance.effects.push(offset);
    group
}

/// Images and paths in `n`.
pub(crate) fn images_and_paths(n: &vectorz_doc::Node) -> (usize, usize) {
    use vectorz_doc::NodeKind;

    let (mut images, mut paths) = (0, 0);
    n.walk(&mut |c| {
        images += usize::from(matches!(c.kind, NodeKind::Image(_)));
        paths += usize::from(matches!(c.kind, NodeKind::Path { .. } | NodeKind::Compound { .. }));
    });
    (images, paths)
}
