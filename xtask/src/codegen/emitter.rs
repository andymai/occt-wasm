//! C++ code emitter for the facade code generator.
//!
//! Emits `kernel.cpp` (method implementations) and `bindings.cpp` (Embind
//! reference) from a slice of [`MethodSpec`] descriptors.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use super::types::{FacadeParam, MethodKind, MethodSpec, ReturnType};

/// Format a [`FacadeParam`] as a C++ formal parameter declaration.
fn param_to_cpp(param: &FacadeParam) -> String {
    match param {
        FacadeParam::ShapeId(name) | FacadeParam::DocId(name) | FacadeParam::Uint32(name) => {
            format!("uint32_t {name}")
        }
        FacadeParam::Double(name) => format!("double {name}"),
        FacadeParam::VectorShapeIds(name) => format!("std::vector<uint32_t> {name}"),
        FacadeParam::Bool(name) => format!("bool {name}"),
        FacadeParam::Int(name) => format!("int {name}"),
        FacadeParam::String(name) | FacadeParam::Bytes(name) => {
            format!("const std::string& {name}")
        }
        FacadeParam::VectorDouble(name) => format!("std::vector<double> {name}"),
        FacadeParam::VectorInt(name) => format!("std::vector<int> {name}"),
    }
}

/// Build the C++ parameter list string for a method signature.
fn param_list(params: &[FacadeParam]) -> String {
    params
        .iter()
        .map(param_to_cpp)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Numbers that may be infinite: a cylinder without an end is a valid cutting tool.
const MAY_BE_INFINITE: &[(&str, &str)] = &[("makeCylinder", "height")];

/// Methods whose own code refuses such a number, with an error that says more.
const CHECK_THEMSELVES: &[&str] = &[
    "approximatePointsWithOptions",
    "exportStl",
    "fillSurface",
    "filletConcave",
    "meshBatch",
    "meshShape",
    "nurbsSurface",
    "offsetFaces",
    "offsetFacesWithHistory",
    "stretch",
    "stretchFace",
    "stretchFaceWithHistory",
    "stretchWithHistory",
    "sweepWithHistory",
    "tessellate",
    "tessellateRelative",
    "xcafExportGLB",
    "xcafExportGLBWithOptions",
    "xcafExportGLTF",
];

/// Open the `try` block, and refuse a number OCCT cannot use before it sees it.
/// A NaN or infinite size can keep OCCT busy forever, or give a broken shape.
fn open_try(buf: &mut String, spec: &MethodSpec) {
    let name = spec.name;
    let _ = writeln!(buf, "    try {{");
    if CHECK_THEMSELVES.contains(&name) {
        return;
    }
    let mut finite = Vec::new();
    for param in spec.params {
        match param {
            FacadeParam::Double(value) if MAY_BE_INFINITE.contains(&(name, value)) => {
                let _ = writeln!(
                    buf,
                    "        requireNumber(\"{name}\", \"{value}\", {value});"
                );
            }
            FacadeParam::Double(value) => finite.push(format!("{{\"{value}\", {value}}}")),
            FacadeParam::VectorDouble(value) => {
                let _ = writeln!(
                    buf,
                    "        requireFinite(\"{name}\", \"{value}\", {value});"
                );
            }
            _ => {}
        }
    }
    if !finite.is_empty() {
        let _ = writeln!(
            buf,
            "        requireFinite(\"{name}\", {{{}}});",
            finite.join(", ")
        );
    }
}

/// Emit a `SimpleShape` method body.
fn emit_simple_shape(buf: &mut String, spec: &MethodSpec) {
    let name = spec.name;
    let cls = spec.occt_class;
    let args = spec.ctor_args;

    let _ = writeln!(
        buf,
        "uint32_t OcctKernel::{name}({params}) {{",
        params = param_list(spec.params)
    );
    open_try(buf, spec);
    let _ = writeln!(buf, "        {cls} maker({args});");
    let _ = writeln!(buf, "        maker.Build();");
    let _ = writeln!(buf, "        if (!maker.IsDone()) {{");
    let _ = writeln!(
        buf,
        "            throw std::runtime_error(\"{name}: construction failed\");"
    );
    let _ = writeln!(buf, "        }}");
    let _ = writeln!(buf, "        return store(maker.Shape());");
    let _ = writeln!(buf, "    }} catch (const Standard_Failure& e) {{");
    let _ = writeln!(
        buf,
        "        throw std::runtime_error(failureMessage(\"{name}\", e));"
    );
    let _ = writeln!(buf, "    }}");
    let _ = writeln!(buf, "}}");
}

/// Emit a `BooleanOp` method body.
///
/// The `ctor_args` field in the spec already contains the full expression
/// (e.g. `"get(a), get(b)"`), so we pass it directly to the OCCT constructor.
fn emit_boolean_op(buf: &mut String, spec: &MethodSpec) {
    let name = spec.name;
    let cls = spec.occt_class;
    let args = spec.ctor_args;

    let _ = writeln!(
        buf,
        "uint32_t OcctKernel::{name}({params}) {{",
        params = param_list(spec.params)
    );
    open_try(buf, spec);
    let _ = writeln!(buf, "        OnCopies<{cls}> op;");
    let _ = writeln!(buf, "        buildBoolean(op, {args});");
    if cls == "BRepAlgoAPI_Fuse" {
        let _ = writeln!(buf, "        recoverLostFuse(op, {{{args}}});");
    }
    let _ = writeln!(buf, "        if (!op.IsDone() || op.HasErrors()) {{");
    let _ = writeln!(
        buf,
        "            throw std::runtime_error(\"{name}: boolean operation failed\");"
    );
    let _ = writeln!(buf, "        }}");
    let _ = writeln!(buf, "        return store(op.Shape());");
    let _ = writeln!(buf, "    }} catch (const Standard_Failure& e) {{");
    let _ = writeln!(
        buf,
        "        throw std::runtime_error(failureMessage(\"{name}\", e));"
    );
    let _ = writeln!(buf, "    }}");
    let _ = writeln!(buf, "}}");
}

/// Emit a `FilletLike` method body.
///
/// Expects params in order: `ShapeId` (solid), `VectorShapeIds` (edges/faces),
/// then one or more scalar params (radius, distance, etc.).
fn emit_fillet_like(buf: &mut String, spec: &MethodSpec) {
    let name = spec.name;
    let cls = spec.occt_class;
    let args = spec.ctor_args;

    let _ = writeln!(
        buf,
        "uint32_t OcctKernel::{name}({params}) {{",
        params = param_list(spec.params)
    );
    open_try(buf, spec);
    let _ = writeln!(buf, "        {cls} maker({args});");

    // Find the vector param and the scalar param(s) for the Add() call.
    let vec_param = spec.params.iter().find_map(|p| {
        if let FacadeParam::VectorShapeIds(n) = p {
            Some(*n)
        } else {
            None
        }
    });
    let scalar_params: Vec<&str> = spec
        .params
        .iter()
        .filter_map(|p| match p {
            FacadeParam::Double(n) | FacadeParam::Int(n) => Some(*n),
            _ => None,
        })
        .collect();

    let solid_param = spec.params.iter().find_map(|p| {
        if let FacadeParam::ShapeId(n) = p {
            Some(*n)
        } else {
            None
        }
    });

    let failure = vec_param.map_or_else(
        || format!("std::string(\"{name}: operation failed\")"),
        |vec_name| {
            let scalar_args = scalar_params.join(", ");
            let _ = writeln!(buf, "        std::vector<TopoDS_Edge> edges;");
            let _ = writeln!(buf, "        edges.reserve({vec_name}.size());");
            let _ = writeln!(buf, "        for (uint32_t eid : {vec_name}) {{");
            let _ = writeln!(buf, "            edges.push_back(TopoDS::Edge(get(eid)));");
            let _ = writeln!(buf, "            maker.Add({scalar_args}, edges.back());");
            let _ = writeln!(buf, "        }}");
            match (cls, solid_param, scalar_params.first()) {
                ("BRepFilletAPI_MakeChamfer", Some(solid), Some(distance)) => format!(
                    "chamferFailure(get({solid}), {distance}, {vec_name}, edges, \"{name}\")"
                ),
                _ => format!("std::string(\"{name}: operation failed\")"),
            }
        },
    );

    let _ = writeln!(buf, "        maker.Build();");
    let _ = writeln!(buf, "        if (!maker.IsDone()) {{");
    let _ = writeln!(buf, "            throw std::runtime_error({failure});");
    let _ = writeln!(buf, "        }}");
    let input = solid_param.unwrap_or("solidId");
    let _ = writeln!(
        buf,
        "        return store(validateFilletResult(unwrapSingletonSolid(maker.Shape()), get({input}), \"{name}\", true));"
    );
    let _ = writeln!(buf, "    }} catch (const Standard_Failure& e) {{");
    let _ = writeln!(
        buf,
        "        throw std::runtime_error(failureMessage(\"{name}\", e));"
    );
    let _ = writeln!(buf, "    }}");
    let _ = writeln!(buf, "}}");
}

/// Emit a `SetupShape` method body.
///
/// Emits `setup_code` verbatim, then constructs the OCCT class with `ctor_args`,
/// and stores the result. No `Build()`/`IsDone()` check.
fn emit_setup_shape(buf: &mut String, spec: &MethodSpec) {
    let name = spec.name;
    let cls = spec.occt_class;
    let args = spec.ctor_args;

    let _ = writeln!(
        buf,
        "uint32_t OcctKernel::{name}({params}) {{",
        params = param_list(spec.params)
    );
    open_try(buf, spec);

    // Emit setup code lines with proper indentation.
    if !spec.setup_code.is_empty() {
        for line in spec.setup_code.lines() {
            let _ = writeln!(buf, "        {line}");
        }
    }

    let _ = writeln!(buf, "        {cls} maker({args});");
    let _ = writeln!(buf, "        return store(maker.Shape());");
    let _ = writeln!(buf, "    }} catch (const Standard_Failure& e) {{");
    let _ = writeln!(
        buf,
        "        throw std::runtime_error(failureMessage(\"{name}\", e));"
    );
    let _ = writeln!(buf, "    }}");
    let _ = writeln!(buf, "}}");
}

/// Map a `ReturnType` to its C++ type spelling.
const fn cpp_return_type(ret: ReturnType) -> &'static str {
    match ret {
        ReturnType::ShapeId | ReturnType::DocId | ReturnType::Uint32 => "uint32_t",
        ReturnType::Bool => "bool",
        ReturnType::Void => "void",
        ReturnType::VectorUint32 | ReturnType::VectorShapeIds => "std::vector<uint32_t>",
        ReturnType::VectorDouble => "std::vector<double>",
        ReturnType::Double => "double",
        ReturnType::String | ReturnType::Bytes => "std::string",
        ReturnType::Int => "int",
        ReturnType::VectorInt | ReturnType::Ancestors => "std::vector<int>",
        ReturnType::BBoxData => "BBoxData",
        ReturnType::NurbsCurveData => "NurbsCurveData",
        ReturnType::CurveData => "CurveData",
        ReturnType::SurfaceData => "SurfaceData",
        ReturnType::EvolutionData => "EvolutionData",
        ReturnType::MeshData => "MeshData",
        ReturnType::MeshBatchData => "MeshBatchData",
        ReturnType::EdgeData => "EdgeData",
        ReturnType::ProjectionData => "ProjectionData",
        ReturnType::XCAFLabelInfo => "XCAFLabelInfo",
    }
}

/// Emit a `CustomBody` method — the `setup_code` field contains the complete body.
fn emit_custom_body(buf: &mut String, spec: &MethodSpec) {
    let name = spec.name;
    let ret_type = cpp_return_type(spec.return_type);

    let _ = writeln!(
        buf,
        "{ret_type} OcctKernel::{name}({params}) {{",
        params = param_list(spec.params)
    );
    open_try(buf, spec);

    for line in spec.setup_code.lines() {
        let _ = writeln!(buf, "        {line}");
    }

    let _ = writeln!(buf, "    }} catch (const Standard_Failure& e) {{");
    let _ = writeln!(
        buf,
        "        throw std::runtime_error(failureMessage(\"{name}\", e));"
    );
    let _ = writeln!(buf, "    }}");
    let _ = writeln!(buf, "}}");
}

/// Emit a `CustomBodyRaw` method — `setup_code` is the full body, emitted with
/// no `Standard_Failure` try/catch wrapper (for methods that never enter OCCT).
fn emit_custom_body_raw(buf: &mut String, spec: &MethodSpec) {
    let ret_type = cpp_return_type(spec.return_type);

    let _ = writeln!(
        buf,
        "{ret_type} OcctKernel::{name}({params}) {{",
        name = spec.name,
        params = param_list(spec.params)
    );

    for line in spec.setup_code.lines() {
        let _ = writeln!(buf, "    {line}");
    }

    let _ = writeln!(buf, "}}");
}

/// Derive the OCCT include header for a class name (e.g. `BRepPrimAPI_MakeBox`
/// becomes `<BRepPrimAPI_MakeBox.hxx>`).
fn class_to_include(cls: &str) -> String {
    format!("{cls}.hxx")
}

/// Collect all unique `#include` paths needed by the given methods.
fn collect_includes(methods: &[&MethodSpec]) -> BTreeSet<String> {
    let mut includes = BTreeSet::new();

    // Always-needed headers.
    includes.insert("Standard_Failure.hxx".to_owned());

    if methods
        .iter()
        .any(|m| matches!(m.return_type, ReturnType::EvolutionData))
    {
        includes.insert("BRepBuilderAPI_MakeShape.hxx".to_owned());
        includes.insert("TopExp.hxx".to_owned());
        includes.insert("TopExp_Explorer.hxx".to_owned());
        includes.insert("NCollection_IndexedMap.hxx".to_owned());
        includes.insert("TopTools_ShapeMapHasher.hxx".to_owned());
    }

    if needs_unwrap_singleton_solid(methods) {
        includes.insert("TopExp_Explorer.hxx".to_owned());
        includes.insert("TopoDS_Shape.hxx".to_owned());
        // validateFilletResult, emitted alongside unwrapSingletonSolid.
        includes.insert("BRepCheck_Analyzer.hxx".to_owned());
        includes.insert("ShapeFix_Shape.hxx".to_owned());
        includes.insert("BRepBndLib.hxx".to_owned());
        includes.insert("BRepBuilderAPI_Copy.hxx".to_owned());
        includes.insert("BRepLib.hxx".to_owned());
        includes.insert("BRep_Tool.hxx".to_owned());
        includes.insert("Bnd_Box.hxx".to_owned());
        includes.insert("Precision.hxx".to_owned());
    }

    if needs_solid_join_type(methods) {
        includes.insert("GeomAbs_JoinType.hxx".to_owned());
    }

    if needs_faulty_edges(methods) {
        includes.insert("BRepAdaptor_Curve.hxx".to_owned());
        includes.insert("BRepFilletAPI_MakeFillet.hxx".to_owned());
        includes.insert("BRep_Tool.hxx".to_owned());
        includes.insert("ChFi3d_ChBuilder.hxx".to_owned());
        includes.insert("Extrema_GenLocateExtPS.hxx".to_owned());
        includes.insert("Extrema_POnSurf.hxx".to_owned());
        includes.insert("Geom2d_Curve.hxx".to_owned());
        includes.insert("GeomAdaptor_Surface.hxx".to_owned());
        includes.insert("Geom_Surface.hxx".to_owned());
        includes.insert("gp.hxx".to_owned());
        includes.insert("gp_Pnt.hxx".to_owned());
        includes.insert("gp_Pnt2d.hxx".to_owned());
        includes.insert("gp_Vec.hxx".to_owned());
        includes.insert("NCollection_DataMap.hxx".to_owned());
        includes.insert("NCollection_IndexedDataMap.hxx".to_owned());
        includes.insert("NCollection_List.hxx".to_owned());
        includes.insert("Precision.hxx".to_owned());
        includes.insert("TopAbs_Orientation.hxx".to_owned());
        includes.insert("TopExp.hxx".to_owned());
        includes.insert("TopExp_Explorer.hxx".to_owned());
        includes.insert("TopTools_ShapeMapHasher.hxx".to_owned());
        includes.insert("TopoDS.hxx".to_owned());
        includes.insert("TopoDS_Edge.hxx".to_owned());
        includes.insert("TopoDS_Face.hxx".to_owned());
    }

    if needs_build_boolean(methods) {
        includes.insert("GProp_GProps.hxx".to_owned());
        includes.insert("NCollection_IndexedMap.hxx".to_owned());
        includes.insert("TopExp.hxx".to_owned());
        includes.insert("TopExp_Explorer.hxx".to_owned());
        includes.insert("TopTools_ShapeMapHasher.hxx".to_owned());
        includes.insert("algorithm".to_owned());
        includes.insert("cmath".to_owned());
        includes.insert("vector".to_owned());
        includes.insert("BRepAlgoAPI_BooleanOperation.hxx".to_owned());
        includes.insert("NCollection_List.hxx".to_owned());
        includes.insert("TopoDS_Shape.hxx".to_owned());
    }

    if needs_finite_check(methods) {
        includes.insert("BRep_Tool.hxx".to_owned());
        includes.insert("NCollection_List.hxx".to_owned());
        includes.insert("Precision.hxx".to_owned());
        includes.insert("TopExp_Explorer.hxx".to_owned());
        includes.insert("TopoDS.hxx".to_owned());
        includes.insert("TopoDS_Shape.hxx".to_owned());
    }

    for spec in methods {
        if matches!(spec.kind, MethodKind::Skip) {
            continue;
        }
        if !spec.occt_class.is_empty() {
            includes.insert(class_to_include(spec.occt_class));
        }
        for inc in spec.includes {
            includes.insert((*inc).to_owned());
        }

        // FilletLike methods need TopoDS.hxx for downcasting.
        if matches!(spec.kind, MethodKind::FilletLike) {
            includes.insert("TopoDS.hxx".to_owned());
        }
    }
    includes
}

/// Group methods by category, preserving insertion order within each group.
fn group_by_category<'a>(methods: &[&'a MethodSpec]) -> Vec<(&'a str, Vec<&'a MethodSpec>)> {
    let mut groups: Vec<(&str, Vec<&MethodSpec>)> = Vec::new();
    for spec in methods {
        if matches!(spec.kind, MethodKind::Skip) {
            continue;
        }
        if let Some(group) = groups.iter_mut().find(|(cat, _)| *cat == spec.category) {
            group.1.push(spec);
        } else {
            groups.push((spec.category, vec![spec]));
        }
    }
    groups
}

/// Do any methods need the `unwrapSingletonSolid` helper?
///
/// Every `FilletLike` method calls it, plus any `CustomBody` spec that names it.
fn needs_unwrap_singleton_solid(methods: &[&MethodSpec]) -> bool {
    methods.iter().any(|m| {
        matches!(m.kind, MethodKind::FilletLike) || m.setup_code.contains("unwrapSingletonSolid")
    })
}

/// Do any methods need the `filletFailure` / `chamferFailure` helpers?
///
/// The `FilletLike` template calls them, as does any `CustomBody` spec that names them.
fn needs_faulty_edges(methods: &[&MethodSpec]) -> bool {
    methods.iter().any(|m| {
        matches!(m.kind, MethodKind::FilletLike)
            || m.setup_code.contains("filletFailure(")
            || m.setup_code.contains("chamferFailure(")
            || m.setup_code.contains("chamferEdgesFailure(")
            || m.setup_code.contains("addFilletRadii(")
    })
}

/// Emit `buildFillet`, which every fillet method goes through.
fn emit_fillet_build(buf: &mut String) {
    for line in [
        "/// A finished fillet: `shape` is the checked result of `maker` on `base`.",
        "struct FilletBuild {",
        "    FilletBase base;",
        "    std::unique_ptr<BRepFilletAPI_MakeFillet> maker;",
        "    TopoDS_Shape shape;",
        "};",
        "",
        "/// Without `ends`, `starts` holds one radius for all edges. After a failure, it tries again with",
        "/// other flat edges gone. They are not all gone at first, because the caller can use the faces",
        "/// that they part.",
        "static FilletBuild buildFillet(const TopoDS_Shape& solid, const std::vector<uint32_t>& edgeIds,",
        "                               const std::vector<TopoDS_Edge>& edges,",
        "                               std::vector<double> starts, std::vector<double> ends,",
        "                               const std::string& op, bool repair) {",
        "    const bool isEven = ends.empty();",
        "    if (isEven) starts = ends = std::vector<double>(edges.size(), starts.at(0));",
        "    const auto fillet = [&](FilletBase base) -> FilletBuild {",
        "        const std::vector<TopoDS_Edge>& on = base.edges;",
        "        if (!on.empty() && std::all_of(on.begin(), on.end(), [](const TopoDS_Edge& edge) { return edge.IsNull(); })) {",
        "            throw std::runtime_error(op + \": nothing to round (the two faces of each edge are parts of one surface)\");",
        "        }",
        "        auto maker = std::make_unique<BRepFilletAPI_MakeFillet>(base.solid);",
        "        if (isEven && !on.empty()) addFilletEdges(*maker, on, starts[0]);",
        "        if (!isEven) addFilletRadii(*maker, edgeIds, on, starts, ends, op.c_str());",
        "        maker->Build();",
        "        if (!maker->IsDone()) {",
        "            throw std::runtime_error(filletFailure(*maker, edgeIds, on, op.c_str()));",
        "        }",
        "        TopoDS_Shape shape =",
        "            validateFilletResult(unwrapSingletonSolid(maker->Shape()), solid, op.c_str(), repair);",
        "        return {std::move(base), std::move(maker), shape};",
        "    };",
        "    std::exception_ptr failure;",
        "    int merged = -1;",
        "    for (const FlatEdges which : {FlatEdges::InReach, FlatEdges::InPlanes, FlatEdges::Beside}) {",
        "        FilletBase base = mergeFlatEdges(solid, edges, starts, ends, which);",
        "        if (base.merged == merged) continue;",
        "        merged = base.merged;",
        "        try {",
        "            return fillet(std::move(base));",
        "        } catch (...) {",
        "            if (!failure) failure = std::current_exception();",
        "        }",
        "    }",
        "    std::rethrow_exception(failure);",
        "}",
        "",
    ] {
        let _ = writeln!(buf, "{line}");
    }
}

/// Do any methods need the `buildBoolean` helper?
///
/// Every `BooleanOp` method calls it, plus any `CustomBody` spec that names it.
fn needs_build_boolean(methods: &[&MethodSpec]) -> bool {
    methods
        .iter()
        .any(|m| matches!(m.kind, MethodKind::BooleanOp) || m.setup_code.contains("buildBoolean("))
}

/// Do any methods need the `isFiniteShape` / `allFinite` OBB guard?
///
/// `buildBoolean` uses it, as do the n-way booleans that name `allFinite`.
fn needs_finite_check(methods: &[&MethodSpec]) -> bool {
    needs_build_boolean(methods) || methods.iter().any(|m| m.setup_code.contains("allFinite("))
}

fn needs_solid_join_type(methods: &[&MethodSpec]) -> bool {
    methods
        .iter()
        .any(|m| m.setup_code.contains("solidJoinType"))
}

fn any_body_calls(methods: &[&MethodSpec], helper: &str) -> bool {
    methods.iter().any(|m| m.setup_code.contains(helper))
}

/// Emit the geometry readers' helpers, each only if a method body calls it.
#[allow(clippy::too_many_lines)]
fn emit_geometry_helpers(buf: &mut String, methods: &[&MethodSpec]) {
    if any_body_calls(methods, "curveKindName(") {
        for line in [
            "static const char* curveKindName(GeomAbs_CurveType type) {",
            "    switch (type) {",
            "    case GeomAbs_Line:",
            "        return \"line\";",
            "    case GeomAbs_Circle:",
            "        return \"circle\";",
            "    case GeomAbs_Ellipse:",
            "        return \"ellipse\";",
            "    case GeomAbs_Hyperbola:",
            "        return \"hyperbola\";",
            "    case GeomAbs_Parabola:",
            "        return \"parabola\";",
            "    case GeomAbs_BezierCurve:",
            "        return \"bezier\";",
            "    case GeomAbs_BSplineCurve:",
            "        return \"bspline\";",
            "    case GeomAbs_OffsetCurve:",
            "        return \"offset\";",
            "    default:",
            "        return \"other\";",
            "    }",
            "}",
            "",
        ] {
            let _ = writeln!(buf, "{line}");
        }
    }
    if any_body_calls(methods, "surfaceKindName(") {
        for line in [
            "static const char* surfaceKindName(GeomAbs_SurfaceType type) {",
            "    switch (type) {",
            "    case GeomAbs_Plane:",
            "        return \"plane\";",
            "    case GeomAbs_Cylinder:",
            "        return \"cylinder\";",
            "    case GeomAbs_Cone:",
            "        return \"cone\";",
            "    case GeomAbs_Sphere:",
            "        return \"sphere\";",
            "    case GeomAbs_Torus:",
            "        return \"torus\";",
            "    case GeomAbs_BezierSurface:",
            "        return \"bezier\";",
            "    case GeomAbs_BSplineSurface:",
            "        return \"bspline\";",
            "    case GeomAbs_SurfaceOfRevolution:",
            "        return \"revolution\";",
            "    case GeomAbs_SurfaceOfExtrusion:",
            "        return \"extrusion\";",
            "    case GeomAbs_OffsetSurface:",
            "        return \"offset\";",
            "    default:",
            "        return \"other\";",
            "    }",
            "}",
            "",
        ] {
            let _ = writeln!(buf, "{line}");
        }
    }
    if any_body_calls(methods, "toNurbsCurveData(") {
        for line in [
            "static NurbsCurveData toNurbsCurveData(const Handle(Geom_BSplineCurve)& curve) {",
            "    NurbsCurveData data;",
            "    data.degree = curve->Degree();",
            "    data.rational = curve->IsRational();",
            "    data.periodic = curve->IsPeriodic();",
            "    const int nbKnots = curve->NbKnots();",
            "    data.knots.reserve(nbKnots);",
            "    data.multiplicities.reserve(nbKnots);",
            "    for (int i = 1; i <= nbKnots; i++) {",
            "        data.knots.push_back(curve->Knot(i));",
            "        data.multiplicities.push_back(curve->Multiplicity(i));",
            "    }",
            "    const int nbPoles = curve->NbPoles();",
            "    data.poles.reserve(3 * static_cast<size_t>(nbPoles));",
            "    for (int i = 1; i <= nbPoles; i++) {",
            "        const gp_Pnt p = curve->Pole(i);",
            "        data.poles.insert(data.poles.end(), {p.X(), p.Y(), p.Z()});",
            "    }",
            "    if (curve->IsRational()) {",
            "        data.weights.reserve(nbPoles);",
            "        for (int i = 1; i <= nbPoles; i++) {",
            "            data.weights.push_back(curve->Weight(i));",
            "        }",
            "    }",
            "    return data;",
            "}",
            "",
        ] {
            let _ = writeln!(buf, "{line}");
        }
    }
    if any_body_calls(methods, "toNurbsSurfaceData(") {
        for line in [
            "static NurbsSurfaceData toNurbsSurfaceData(const Handle(Geom_BSplineSurface)& surface) {",
            "    NurbsSurfaceData data;",
            "    data.degreeU = surface->UDegree();",
            "    data.degreeV = surface->VDegree();",
            "    data.nbPolesU = surface->NbUPoles();",
            "    data.nbPolesV = surface->NbVPoles();",
            "    data.periodicU = surface->IsUPeriodic();",
            "    data.periodicV = surface->IsVPeriodic();",
            "    for (int i = 1; i <= surface->NbUKnots(); i++) {",
            "        data.knotsU.push_back(surface->UKnot(i));",
            "        data.multiplicitiesU.push_back(surface->UMultiplicity(i));",
            "    }",
            "    for (int i = 1; i <= surface->NbVKnots(); i++) {",
            "        data.knotsV.push_back(surface->VKnot(i));",
            "        data.multiplicitiesV.push_back(surface->VMultiplicity(i));",
            "    }",
            "    const size_t count = static_cast<size_t>(data.nbPolesU) * data.nbPolesV;",
            "    const bool rational = surface->IsURational() || surface->IsVRational();",
            "    data.poles.reserve(3 * count);",
            "    if (rational) {",
            "        data.weights.reserve(count);",
            "    }",
            "    for (int i = 1; i <= data.nbPolesU; i++) {",
            "        for (int j = 1; j <= data.nbPolesV; j++) {",
            "            const gp_Pnt p = surface->Pole(i, j);",
            "            data.poles.insert(data.poles.end(), {p.X(), p.Y(), p.Z()});",
            "            if (rational) {",
            "                data.weights.push_back(surface->Weight(i, j));",
            "            }",
            "        }",
            "    }",
            "    return data;",
            "}",
            "",
        ] {
            let _ = writeln!(buf, "{line}");
        }
    }
}

/// Emit static helper functions that generated methods depend on.
///
/// Emits `unwrapSingletonSolid` + `validateFilletResult` for the fillet/chamfer
/// family, `solidJoinType` for the 3D offset join variants, `buildBoolean` for
/// the two-operand booleans, `buildEvolution` if any method returns
/// `EvolutionData`, and the geometry readers' helpers.
#[allow(clippy::too_many_lines)]
fn emit_helper_functions(buf: &mut String, methods: &[&MethodSpec]) {
    let needs_evolution = methods
        .iter()
        .any(|m| matches!(m.return_type, ReturnType::EvolutionData));
    let needs_unwrap = needs_unwrap_singleton_solid(methods);
    let needs_join = needs_solid_join_type(methods);
    let needs_boolean = needs_build_boolean(methods);
    let needs_finite = needs_finite_check(methods);
    let needs_faulty = needs_faulty_edges(methods);

    let needs_geometry = [
        "curveKindName(",
        "surfaceKindName(",
        "toNurbsCurveData(",
        "toNurbsSurfaceData(",
    ]
    .iter()
    .any(|helper| any_body_calls(methods, helper));

    if needs_evolution
        || needs_unwrap
        || needs_join
        || needs_boolean
        || needs_finite
        || needs_faulty
        || needs_geometry
    {
        let _ = writeln!(buf, "// === helper functions ===");
        let _ = writeln!(buf);
    }

    emit_geometry_helpers(buf, methods);

    if needs_join {
        for line in [
            "/// Map a raw join code for the 3D offset family (shell/offset and their",
            "/// history variants). The codes are the ones `offsetWire2D` takes: 0 = Arc,",
            "/// 1 = Intersection. `BRepOffset_MakeOffset` has no branch for",
            "/// `GeomAbs_Tangent` (raw 2), so it is rejected instead of passed on.",
            "static GeomAbs_JoinType solidJoinType(int joinType, const char* op) {",
            "    switch (joinType) {",
            "    case 0: return GeomAbs_Arc;",
            "    case 1: return GeomAbs_Intersection;",
            "    default:",
            "        throw std::runtime_error(std::string(op) +",
            "                                 \": joinType must be Arc (0) or Intersection (1)\");",
            "    }",
            "}",
        ] {
            let _ = writeln!(buf, "{line}");
        }
        let _ = writeln!(buf);
    }

    if needs_finite {
        for line in [
            "/// True when no face or edge of `shape` is unbounded.",
            "///",
            "/// An oriented bounding box cannot enclose infinite geometry, so with OBB on",
            "/// the interference pre-check drops every pair involving it and a cut by a",
            "/// half-space silently does nothing. An unbounded face (an infinite plane)",
            "/// has no edges; a half-infinite one has an edge with an infinite range.",
            "static bool isFiniteShape(const TopoDS_Shape& shape) {",
            "    for (TopExp_Explorer ex(shape, TopAbs_FACE); ex.More(); ex.Next()) {",
            "        if (!TopExp_Explorer(ex.Current(), TopAbs_EDGE).More()) return false;",
            "    }",
            "    for (TopExp_Explorer ex(shape, TopAbs_EDGE); ex.More(); ex.Next()) {",
            "        double first = 0.0;",
            "        double last = 0.0;",
            "        BRep_Tool::Range(TopoDS::Edge(ex.Current()), first, last);",
            "        if (Precision::IsInfinite(first) || Precision::IsInfinite(last)) return false;",
            "    }",
            "    return true;",
            "}",
            "",
            "static bool allFinite(const NCollection_List<TopoDS_Shape>& shapes) {",
            "    for (const TopoDS_Shape& shape : shapes) {",
            "        if (!isFiniteShape(shape)) return false;",
            "    }",
            "    return true;",
            "}",
        ] {
            let _ = writeln!(buf, "{line}");
        }
        let _ = writeln!(buf);
    }

    if needs_boolean {
        for line in [
            "/// Run a two-operand boolean, building it exactly once.",
            "///",
            "/// The two-shape `BRepAlgoAPI_*` constructors already call `Build()`, and",
            "/// `Build()` starts by clearing the previous result, so constructing with the",
            "/// shapes and then calling `Build()` computes the whole boolean twice. OBB",
            "/// matches `fuseAll`/`cutAll`: a tighter interference pre-check, used only",
            "/// when both operands are finite.",
            "static void buildBoolean(BRepAlgoAPI_BooleanOperation& op, const TopoDS_Shape& a,",
            "                         const TopoDS_Shape& b) {",
            "    NCollection_List<TopoDS_Shape> args;",
            "    args.Append(a);",
            "    NCollection_List<TopoDS_Shape> tools;",
            "    tools.Append(b);",
            "    op.SetArguments(args);",
            "    op.SetTools(tools);",
            "    op.SetUseOBB(allFinite(args) && allFinite(tools));",
            "    op.Build();",
            "}",
            "",
            "/// A fuse can drop a whole operand without an error: where two edges lie a",
            "/// few 1e-7 apart, closer than they should be but further than their",
            "/// tolerances reach, the split faces do not close and the solid they came",
            "/// from is left out. No face of that operand, nor any piece of one, is then",
            "/// in the result, as for an operand inside the others; only the volume tells",
            "/// the two apart, as a union never holds less than any operand. So the volume",
            "/// is read only for an operand that left nothing in the result, and a fuzzy",
            "/// value lets the edges meet. The margin is wide of BRepGProp's error on",
            "/// spline faces.",
            "static void recoverLostFuse(BRepAlgoAPI_BooleanOperation& op,",
            "                            const std::vector<TopoDS_Shape>& operands) {",
            "    const auto volume = [](const TopoDS_Shape& shape) {",
            "        GProp_GProps props;",
            "        volumeProperties(shape, props);",
            "        return std::abs(props.Mass());",
            "    };",
            "    std::vector<double> volumes(operands.size(), -1.0);",
            "    const double asked = op.FuzzyValue();",
            "    for (double fuzzy : {1.0e-6, 1.0e-5, 1.0e-4}) {",
            "        // A retry never narrows the gaps the caller asked to merge.",
            "        if (fuzzy <= asked) continue;",
            "        if (op.HasErrors()) return;",
            "        NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher> kept;",
            "        TopExp::MapShapes(op.Shape(), TopAbs_FACE, kept);",
            "        // The history alone cannot say: a face of a lost operand can be",
            "        // neither deleted nor modified, and still be missing.",
            "        const auto vanished = [&](const TopoDS_Shape& shape) {",
            "            TopExp_Explorer ex(shape, TopAbs_FACE);",
            "            if (!ex.More()) return false;",
            "            for (; ex.More(); ex.Next()) {",
            "                if (kept.Contains(ex.Current())) return false;",
            "                for (const TopoDS_Shape& piece : op.Modified(ex.Current())) {",
            "                    if (kept.Contains(piece)) return false;",
            "                }",
            "            }",
            "            return true;",
            "        };",
            "        double needed = 0;",
            "        for (size_t i = 0; i < operands.size(); ++i) {",
            "            if (!vanished(operands[i])) continue;",
            "            if (volumes[i] < 0) volumes[i] = volume(operands[i]);",
            "            needed = std::max(needed, volumes[i]);",
            "        }",
            "        if (needed == 0 || volume(op.Shape()) >= 0.99 * needed) return;",
            "        op.SetFuzzyValue(fuzzy);",
            "        op.Build();",
            "    }",
            "}",
        ] {
            let _ = writeln!(buf, "{line}");
        }
        let _ = writeln!(buf);
    }

    if needs_faulty {
        for line in [
            "/// `<op>: operation failed`, plus the caller's ids of the edges that lie on a",
            "/// contour OCCT could not build: ` [faulty edges: 3,7]`. brepjs parses this",
            "/// suffix to point at the failing edges, so keep its shape.",
            "template <typename ContourOf>",
            "static std::string localOperationFailure(const char* op,",
            "                                         const std::vector<uint32_t>& edgeIds,",
            "                                         const std::vector<TopoDS_Edge>& edges,",
            "                                         const std::vector<int>& faultyContours,",
            "                                         ContourOf contourOf) {",
            "    std::string listed;",
            "    for (size_t i = 0; i < edges.size() && i < edgeIds.size(); ++i) {",
            "        const int contour = contourOf(edges[i]);",
            "        if (std::find(faultyContours.begin(), faultyContours.end(), contour) ==",
            "            faultyContours.end()) {",
            "            continue;",
            "        }",
            "        if (!listed.empty()) listed += \",\";",
            "        listed += std::to_string(edgeIds[i]);",
            "    }",
            "    std::string message = std::string(op) + \": operation failed\";",
            "    if (!listed.empty()) message += \" [faulty edges: \" + listed + \"]\";",
            "    return message;",
            "}",
            "",
            "static std::string filletFailure(const BRepFilletAPI_MakeFillet& maker,",
            "                                 const std::vector<uint32_t>& edgeIds,",
            "                                 const std::vector<TopoDS_Edge>& edges, const char* op) {",
            "    std::vector<int> faulty;",
            "    for (int i = 1; i <= maker.NbFaultyContours(); ++i) {",
            "        faulty.push_back(maker.FaultyContour(i));",
            "    }",
            "    return localOperationFailure(op, edgeIds, edges, faulty,",
            "                                 [&](const TopoDS_Edge& e) { return maker.Contour(e); });",
            "}",
            "",
            "/// A null edge is a flat edge, which has nothing to round (see `mergeFlatEdges`).",
            "static void addFilletEdges(BRepFilletAPI_MakeFillet& maker,",
            "                           const std::vector<TopoDS_Edge>& edges, double radius) {",
            "    for (const TopoDS_Edge& edge : edges) {",
            "        if (!edge.IsNull()) maker.Add(radius, edge);",
            "    }",
            "}",
            "",
            "/// `<op>: edges a and b are tangent-continuous ...`, naming the caller's ids.",
            "static std::string tangentJoinMessage(const char* op, uint32_t a, uint32_t b,",
            "                                      const std::string& what) {",
            "    return std::string(op) + \": edges \" + std::to_string(a) + \" and \" + std::to_string(b) +",
            "           \" are tangent-continuous, so OCCT builds them as one contour; \" + what;",
            "}",
            "",
            "static bool sameValue(double a, double b) {",
            "    return std::abs(a - b) <= Precision::Confusion() * std::max({1.0, std::abs(a), std::abs(b)});",
            "}",
            "",
            "/// Add every edge to a fillet, each with its own radius: constant when",
            "/// `starts[i] == ends[i]`, otherwise linear from the edge's first vertex (at its",
            "/// first curve parameter) to its last.",
            "///",
            "/// OCCT keeps one continuous radius law per contour of tangent-continuous",
            "/// edges, and `Add(r, edge)` on an edge already in a contour overwrites the",
            "/// radius the earlier edge set at their shared vertex, silently turning it into",
            "/// a taper. So the edges are added first, then each edge's radii are set at its",
            "/// index in its contour, swapped where the contour runs against the edge. Two",
            "/// given edges that meet must agree on the radius at their joint, since a",
            "/// fillet cannot jump there; an edge left out of the list blends between its",
            "/// neighbours.",
            "///",
            "/// A radius of 0 is refused anywhere the fillet continues past the vertex (a",
            "/// joint inside the contour, or any vertex of a closed one). OCCT returns a",
            "/// valid solid for both but drops the fillet beyond a pinch in an open contour",
            "/// and keeps a closed edge's first radius all the way round, so only an open",
            "/// end can run out to 0.",
            "static void addFilletRadii(BRepFilletAPI_MakeFillet& maker, const std::vector<uint32_t>& edgeIds,",
            "                           const std::vector<TopoDS_Edge>& edges, const std::vector<double>& starts,",
            "                           const std::vector<double>& ends, const char* op) {",
            "    for (size_t i = 0; i < edges.size(); ++i) {",
            "        if (!(starts[i] >= 0.0 && ends[i] >= 0.0 && std::isfinite(starts[i]) &&",
            "              std::isfinite(ends[i]))) {",
            "            throw std::runtime_error(std::string(op) + \": every radius must be finite and not negative\");",
            "        }",
            "        if (starts[i] == 0.0 && ends[i] == 0.0) {",
            "            throw std::runtime_error(std::string(op) + \": edge \" + std::to_string(edgeIds[i]) +",
            "                                     \" has radius 0 at both ends\");",
            "        }",
            "        if (edges[i].IsNull()) continue;",
            "        maker.Add(edges[i]);",
            "        if (maker.Contour(edges[i]) == 0) {",
            "            throw std::runtime_error(std::string(op) + \": edge \" + std::to_string(edgeIds[i]) +",
            "                                     \" cannot be filleted (it does not join two faces of the solid)\");",
            "        }",
            "    }",
            "    struct Radii {",
            "        bool set = false;",
            "        double first = 0.0;",
            "        double last = 0.0;",
            "        uint32_t id = 0;",
            "    };",
            "    for (int contour = 1; contour <= maker.NbContours(); ++contour) {",
            "        const int count = maker.NbEdges(contour);",
            "        std::vector<Radii> along(static_cast<size_t>(count) + 1);",
            "        for (size_t i = 0; i < edges.size(); ++i) {",
            "            if (maker.Contour(edges[i]) != contour) continue;",
            "            for (int j = 1; j <= count; ++j) {",
            "                const TopoDS_Edge& stored = maker.Edge(contour, j);",
            "                if (!stored.IsSame(edges[i])) continue;",
            "                const bool reversed = stored.Orientation() == TopAbs_REVERSED;",
            "                along[j] = {true, reversed ? ends[i] : starts[i], reversed ? starts[i] : ends[i],",
            "                            edgeIds[i]};",
            "            }",
            "        }",
            "        auto checkJoint = [&](int a, int b) {",
            "            if (!along[a].set || !along[b].set || sameValue(along[a].last, along[b].first)) return;",
            "            std::ostringstream radii;",
            "            radii << along[a].last << \" and \" << along[b].first;",
            "            throw std::runtime_error(tangentJoinMessage(",
            "                op, along[a].id, along[b].id,",
            "                \"a fillet radius cannot jump where they meet (\" + radii.str() +",
            "                    \"), so give both the same radius there, tapering one if needed\"));",
            "        };",
            "        const bool closed = maker.Closed(contour);",
            "        for (int j = 1; j < count; ++j) checkJoint(j, j + 1);",
            "        if (count > 1 && closed) checkJoint(count, 1);",
            "        for (int j = 1; j <= count; ++j) {",
            "            if (!along[j].set) continue;",
            "            const bool openFirst = j == 1 && !closed;",
            "            const bool openLast = j == count && !closed;",
            "            if ((along[j].first == 0.0 && !openFirst) || (along[j].last == 0.0 && !openLast)) {",
            "                throw std::runtime_error(",
            "                    std::string(op) + \": edge \" + std::to_string(along[j].id) +",
            "                    \" has radius 0 where its fillet continues past the vertex; a radius can only run out to 0 \"",
            "                    \"at an open end of a chain of tangent-continuous edges\");",
            "            }",
            "            maker.SetRadius(along[j].first, along[j].last, contour, j);",
            "        }",
            "    }",
            "}",
            "",
            "/// One edge of a chamfer: `distance` is set back on `face`, and the other side",
            "/// takes `second`, a distance or (when `byAngle`) an angle in radians.",
            "/// `faceGiven` is false when `face` is only the edge's default first face.",
            "struct ChamferEdge {",
            "    TopoDS_Edge edge;",
            "    TopoDS_Face face;",
            "    double distance;",
            "    double second;",
            "    bool byAngle;",
            "    bool faceGiven;",
            "};",
            "",
            "/// Equal distances add the symmetric chamfer `chamfer` builds. Works on both",
            "/// `BRepFilletAPI_MakeChamfer` and `ChFi3d_ChBuilder`, which share these calls.",
            "template <typename Builder>",
            "static void addChamferEdge(Builder& builder, const ChamferEdge& c) {",
            "    if (c.byAngle) {",
            "        builder.AddDA(c.distance, c.second, c.edge, c.face);",
            "    } else if (c.distance == c.second) {",
            "        builder.Add(c.distance, c.edge);",
            "    } else {",
            "        builder.Add(c.distance, c.second, c.edge, c.face);",
            "    }",
            "}",
            "",
            "/// A face of the solid and the sense it runs one of its edges in.",
            "struct FaceSense {",
            "    TopoDS_Face face;",
            "    TopAbs_Orientation sense;",
            "};",
            "",
            "/// Which side of a contour each face of an edge lies on, as a flag that is the",
            "/// same for every face on one side along a tangent chain. A face runs its",
            "/// boundary edges in its own sense, the reverse of the face across each edge,",
            "/// so comparing that sense with the direction the contour runs through the",
            "/// edge separates the two sides. Both senses come from maps built once per",
            "/// check, so a long chain costs one pass over it rather than one per lookup.",
            "class ChamferSides {",
            "public:",
            "    ChamferSides(const TopoDS_Shape& solid, const BRepFilletAPI_MakeChamfer& maker)",
            "        : solid_(solid), maker_(maker) {}",
            "",
            "    bool side(int contour, const TopoDS_Edge& edge, const TopoDS_Face& face) {",
            "        TopAbs_Orientation alongContour = TopAbs_FORWARD;",
            "        if (const TopAbs_Orientation* found = along(contour).Seek(edge)) {",
            "            alongContour = *found;",
            "        }",
            "        return (inFace(edge, face) == TopAbs_FORWARD) == (alongContour == TopAbs_FORWARD);",
            "    }",
            "",
            "    /// The solid's faces around `edge` with their senses, listed as",
            "    /// TopExp::MapShapesAndAncestors lists them; null for an edge of no face.",
            "    const std::vector<FaceSense>* faces(const TopoDS_Edge& edge) {",
            "        return senses().Seek(edge);",
            "    }",
            "",
            "private:",
            "    using Senses = NCollection_DataMap<TopoDS_Shape, TopAbs_Orientation, TopTools_ShapeMapHasher>;",
            "    struct Contour {",
            "        bool mapped = false;",
            "        Senses senses;",
            "    };",
            "",
            "    const NCollection_DataMap<TopoDS_Shape, std::vector<FaceSense>, TopTools_ShapeMapHasher>&",
            "    senses() {",
            "        if (!facesMapped_) {",
            "            facesMapped_ = true;",
            "            for (TopExp_Explorer f(solid_, TopAbs_FACE); f.More(); f.Next()) {",
            "                const TopoDS_Face& face = TopoDS::Face(f.Current());",
            "                for (TopExp_Explorer e(face, TopAbs_EDGE); e.More(); e.Next()) {",
            "                    std::vector<FaceSense>* list = faces_.ChangeSeek(e.Current());",
            "                    if (list == nullptr) list = faces_.Bound(e.Current(), {});",
            "                    list->push_back({face, e.Current().Orientation()});",
            "                }",
            "            }",
            "        }",
            "        return faces_;",
            "    }",
            "",
            "    /// How the contour runs each of its edges, the first time it lists one.",
            "    const Senses& along(int contour) {",
            "        if (contour >= static_cast<int>(contours_.size())) {",
            "            contours_.resize(static_cast<size_t>(contour) + 1);",
            "        }",
            "        Contour& c = contours_[static_cast<size_t>(contour)];",
            "        if (!c.mapped) {",
            "            c.mapped = true;",
            "            for (int j = 1; j <= maker_.NbEdges(contour); ++j) {",
            "                const TopoDS_Edge& edge = maker_.Edge(contour, j);",
            "                if (!c.senses.IsBound(edge)) c.senses.Bind(edge, edge.Orientation());",
            "            }",
            "        }",
            "        return c.senses;",
            "    }",
            "",
            "    /// The sense `face` runs `edge` in, the first time it does.",
            "    TopAbs_Orientation inFace(const TopoDS_Edge& edge, const TopoDS_Face& face) {",
            "        if (const std::vector<FaceSense>* list = senses().Seek(edge)) {",
            "            for (const FaceSense& f : *list) {",
            "                if (f.face.IsEqual(face)) return f.sense;",
            "            }",
            "        }",
            "        for (TopExp_Explorer ex(face, TopAbs_EDGE); ex.More(); ex.Next()) {",
            "            if (ex.Current().IsSame(edge)) return ex.Current().Orientation();",
            "        }",
            "        return TopAbs_FORWARD;",
            "    }",
            "",
            "    const TopoDS_Shape& solid_;",
            "    const BRepFilletAPI_MakeChamfer& maker_;",
            "    bool facesMapped_ = false;",
            "    NCollection_DataMap<TopoDS_Shape, std::vector<FaceSense>, TopTools_ShapeMapHasher> faces_;",
            "    std::vector<Contour> contours_;",
            "};",
            "",
            "/// A face of an edge, ready to cut chamfer sections through: the edge's curve",
            "/// on it, its surface, and whether its normal crossed with the edge's curve",
            "/// points out of the face. The direction into a face is its outward normal",
            "/// crossed with the edge as the face runs it (ChFi3d::DefineConnectType's",
            "/// convention).",
            "struct SectionFace {",
            "    Handle(Geom2d_Curve) pcurve;",
            "    Handle(Geom_Surface) surface;",
            "    bool flip;",
            "};",
            "",
            "static SectionFace sectionFace(const TopoDS_Edge& edge, const TopoDS_Face& face) {",
            "    TopoDS_Edge inFace = edge;",
            "    for (TopExp_Explorer ex(face, TopAbs_EDGE); ex.More(); ex.Next()) {",
            "        if (ex.Current().IsSame(edge)) {",
            "            inFace = TopoDS::Edge(ex.Current());",
            "            break;",
            "        }",
            "    }",
            "    double first = 0.0;",
            "    double last = 0.0;",
            "    return {BRep_Tool::CurveOnSurface(inFace, face, first, last), BRep_Tool::Surface(face),",
            "            (face.Orientation() == TopAbs_REVERSED) != (inFace.Orientation() == TopAbs_REVERSED)};",
            "}",
            "",
            "/// The unit direction into `face` square to its edge at curve parameter `t`,",
            "/// where the edge's curve has derivative `tangent`, and the UV of that point",
            "/// on the face's surface. False where either is degenerate.",
            "static bool intoFace(const SectionFace& face, const gp_Vec& tangent, double t, gp_Vec& into,",
            "                     gp_Pnt2d& uv) {",
            "    if (face.pcurve.IsNull()) return false;",
            "    uv = face.pcurve->Value(t);",
            "    gp_Pnt point;",
            "    gp_Vec du;",
            "    gp_Vec dv;",
            "    face.surface->D1(uv.X(), uv.Y(), point, du, dv);",
            "    into = du.Crossed(dv).Crossed(tangent);",
            "    if (into.Magnitude() <= gp::Resolution()) return false;",
            "    into.Normalize();",
            "    if (face.flip) into.Reverse();",
            "    return true;",
            "}",
            "",
            "/// True when `surface` runs straight from `from` along `direction` for",
            "/// `length`: the point there lies on it, with the normal there still square to",
            "/// `direction`. OCCT measures a distance-angle chamfer's distance as a chord",
            "/// and its angle from the surface's tangent at the chord's far end",
            "/// (BlendFunc_ChAsym), so the triangle in farSetback holds only then.",
            "static bool straightAcross(const Handle(Geom_Surface)& surface, const gp_Pnt2d& uv,",
            "                           const gp_Pnt& from, const gp_Vec& direction, double length) {",
            "    const double tolerance = Precision::Confusion() * std::max(1.0, length);",
            "    GeomAdaptor_Surface adaptor(surface);",
            "    Extrema_GenLocateExtPS projection(adaptor);",
            "    projection.Perform(from.Translated(direction * length), uv.X(), uv.Y());",
            "    if (!projection.IsDone() || projection.SquareDistance() > tolerance * tolerance) {",
            "        return false;",
            "    }",
            "    double u = 0.0;",
            "    double v = 0.0;",
            "    projection.Point().Parameter(u, v);",
            "    gp_Pnt point;",
            "    gp_Vec du;",
            "    gp_Vec dv;",
            "    surface->D1(u, v, point, du, dv);",
            "    const gp_Vec normal = du.Crossed(dv);",
            "    return normal.Magnitude() > gp::Resolution() &&",
            "           std::abs(normal.Normalized().Dot(direction)) <= Precision::Confusion();",
            "}",
            "",
            "/// The setback a distance-angle chamfer makes on the face across from its",
            "/// reference face. In the plane square to the edge it cuts a triangle off the",
            "/// corner, with `dihedral` (the angle between the faces) at the edge and",
            "/// `angle` at its setback `distance` on the reference face, so the law of",
            "/// sines gives the side across, where the chamfer meets that face at",
            "/// pi - dihedral - angle. ChFi3d_ChBuilder seeds its section solver the same",
            "/// way. False where the chamfer cannot reach the other face.",
            "static bool farSetback(double distance, double angle, double dihedral, double& setback) {",
            "    const double across = std::sin(dihedral + angle);",
            "    if (!(across > 0.0)) return false;",
            "    setback = distance * std::sin(angle) / across;",
            "    return true;",
            "}",
            "",
            "/// A contour's first distance-angle chamfer at one point of the contour: the",
            "/// faces' dihedral angle there, its setback on the face across from its",
            "/// reference face, and whether both faces run straight out to its setbacks.",
            "struct RestatedSample {",
            "    double dihedral;",
            "    double across;",
            "    bool straight;",
            "};",
            "",
            "/// Distance-angle chamfer `a`, the first of contour `contour`, at samples along",
            "/// every edge of the contour, its tangent vertices included. OCCT builds `a`'s",
            "/// along the whole contour, so this is what every chamfer stated from the",
            "/// other side must match; it is gathered once per contour. Points where `a`",
            "/// cannot reach the other face are left out: OCCT fails the contour there and",
            "/// reports it.",
            "static std::vector<RestatedSample> restateAlongContour(ChamferSides& sides,",
            "                                                      const BRepFilletAPI_MakeChamfer& maker,",
            "                                                      int contour, const ChamferEdge& a) {",
            "    const bool aSide = sides.side(contour, a.edge, a.face);",
            "    const int intervals = 8;",
            "    std::vector<RestatedSample> samples;",
            "    for (int j = 1; j <= maker.NbEdges(contour); ++j) {",
            "        const TopoDS_Edge& edge = maker.Edge(contour, j);",
            "        const std::vector<FaceSense>* faces = sides.faces(edge);",
            "        if (faces == nullptr) continue;",
            "        TopoDS_Face onA;",
            "        TopoDS_Face across;",
            "        for (const FaceSense& face : *faces) {",
            "            if (sides.side(contour, edge, face.face) == aSide) {",
            "                onA = face.face;",
            "            } else {",
            "                across = face.face;",
            "            }",
            "        }",
            "        if (onA.IsNull() || across.IsNull()) continue;",
            "        const SectionFace faceA = sectionFace(edge, onA);",
            "        const SectionFace faceB = sectionFace(edge, across);",
            "        BRepAdaptor_Curve curve(edge);",
            "        const double first = curve.FirstParameter();",
            "        const double step = (curve.LastParameter() - first) / intervals;",
            "        for (int k = 0; k <= intervals; ++k) {",
            "            const double t = first + step * k;",
            "            gp_Pnt point;",
            "            gp_Vec tangent;",
            "            curve.D1(t, point, tangent);",
            "            gp_Vec intoA;",
            "            gp_Vec intoB;",
            "            gp_Pnt2d uvA;",
            "            gp_Pnt2d uvB;",
            "            if (!intoFace(faceA, tangent, t, intoA, uvA) ||",
            "                !intoFace(faceB, tangent, t, intoB, uvB)) {",
            "                continue;",
            "            }",
            "            const double dihedral = intoA.Angle(intoB);",
            "            double aAcross = 0.0;",
            "            if (!farSetback(a.distance, a.second, dihedral, aAcross)) continue;",
            "            const bool straight = straightAcross(faceA.surface, uvA, point, intoA, a.distance) &&",
            "                                  straightAcross(faceB.surface, uvB, point, intoB, aAcross);",
            "            samples.push_back({dihedral, aAcross, straight});",
            "        }",
            "    }",
            "    return samples;",
            "}",
            "",
            "/// Distance-angle chamfer `b`, measured from a face on the other side of its",
            "/// contour from `a`, the contour's first, must describe `a`'s chamfer from",
            "/// its side wherever the contour runs, setting back on each face what `a`",
            "/// does at every one of `samples` (restateAlongContour). Where a face curves",
            "/// away before a setback, the triangle does not hold and the two cannot be",
            "/// matched.",
            "static void checkOppositeDistAngles(const std::vector<RestatedSample>& samples,",
            "                                    const ChamferEdge& a, const ChamferEdge& b, uint32_t aId,",
            "                                    uint32_t bId, const char* op) {",
            "    bool curved = false;",
            "    for (const RestatedSample& sample : samples) {",
            "        if (!sample.straight) {",
            "            curved = true;",
            "            continue;",
            "        }",
            "        double bAcross = 0.0;",
            "        if (farSetback(b.distance, b.second, sample.dihedral, bAcross) &&",
            "            sameValue(b.distance, sample.across) && sameValue(bAcross, a.distance)) {",
            "            continue;",
            "        }",
            "        std::ostringstream what;",
            "        what << \"measured from opposite faces, their distance-angle chamfers differ where \"",
            "                \"the faces meet at \"",
            "             << sample.dihedral * 180.0 / M_PI << \" degrees (there edge \" << aId << \"'s is \"",
            "             << sample.across << \" at \" << (M_PI - sample.dihedral - a.second) * 180.0 / M_PI",
            "             << \" degrees from edge \" << bId << \"'s reference face)\";",
            "        throw std::runtime_error(tangentJoinMessage(op, aId, bId, what.str()));",
            "    }",
            "    if (curved) {",
            "        throw std::runtime_error(tangentJoinMessage(",
            "            op, aId, bId,",
            "            \"a face along it curves away from the edge within the chamfer, so \"",
            "            \"distance-angle chamfers measured from opposite faces cannot be matched; \"",
            "            \"measure theirs from faces on the same side of the chain\"));",
            "    }",
            "}",
            "",
            "/// OCCT chamfers a contour of tangent-continuous edges with the chamfer of the",
            "/// first edge added, measured from that edge's face on the same side all along",
            "/// the chain, and ignores any later edge of it. So the given edges of one",
            "/// contour must ask for the same chamfer once their setbacks are matched face",
            "/// to face: (1, 3) from the top face and (3, 1) from the side face agree. An",
            "/// edge without a reference face follows the first edge's side. Distance-angle",
            "/// chamfers from opposite sides are matched by checkOppositeDistAngles.",
            "static void checkChamferContours(const TopoDS_Shape& solid,",
            "                                 const BRepFilletAPI_MakeChamfer& maker,",
            "                                 const std::vector<uint32_t>& edgeIds,",
            "                                 const std::vector<ChamferEdge>& specs, const char* op) {",
            "    struct Contour {",
            "        bool seen = false;",
            "        size_t first = 0;",
            "        bool restated = false;",
            "        std::vector<RestatedSample> samples;",
            "        bool matched = false;",
            "        double matchedDistance = 0.0;",
            "        double matchedAngle = 0.0;",
            "    };",
            "    std::vector<Contour> contours(static_cast<size_t>(maker.NbContours()) + 1);",
            "    ChamferSides sides(solid, maker);",
            "    for (size_t i = 0; i < specs.size(); ++i) {",
            "        const int contour = maker.Contour(specs[i].edge);",
            "        if (contour == 0) {",
            "            throw std::runtime_error(std::string(op) + \": edge \" + std::to_string(edgeIds[i]) +",
            "                                     \" cannot be chamfered (it does not join two faces of the solid)\");",
            "        }",
            "        if (contour >= static_cast<int>(contours.size())) {",
            "            contours.resize(static_cast<size_t>(contour) + 1);",
            "        }",
            "        Contour& c = contours[static_cast<size_t>(contour)];",
            "        if (!c.seen) {",
            "            c.seen = true;",
            "            c.first = i;",
            "            continue;",
            "        }",
            "        const ChamferEdge& a = specs[c.first];",
            "        const ChamferEdge& b = specs[i];",
            "        const bool sameSide = !b.faceGiven || sides.side(contour, a.edge, a.face) ==",
            "                                                  sides.side(contour, b.edge, b.face);",
            "        if (a.byAngle && b.byAngle && !sameSide) {",
            "            // The same numbers compare the same against the same samples.",
            "            if (c.matched && b.distance == c.matchedDistance && b.second == c.matchedAngle) {",
            "                continue;",
            "            }",
            "            if (!c.restated) {",
            "                c.samples = restateAlongContour(sides, maker, contour, a);",
            "                c.restated = true;",
            "            }",
            "            checkOppositeDistAngles(c.samples, a, b, edgeIds[c.first], edgeIds[i], op);",
            "            c.matched = true;",
            "            c.matchedDistance = b.distance;",
            "            c.matchedAngle = b.second;",
            "            continue;",
            "        }",
            "        const bool agrees =",
            "            a.byAngle == b.byAngle &&",
            "            (sameSide ? sameValue(a.distance, b.distance) && sameValue(a.second, b.second)",
            "                      : sameValue(a.distance, b.second) && sameValue(a.second, b.distance));",
            "        if (!agrees) {",
            "            throw std::runtime_error(tangentJoinMessage(",
            "                op, edgeIds[c.first], edgeIds[i],",
            "                \"a contour takes a single chamfer, so give them the same setback on each side\"));",
            "        }",
            "    }",
            "}",
            "/// Check per-edge chamfer arrays and resolve each edge's reference face: the",
            "/// given one (it must be adjacent to the edge), or for an empty list or a 0",
            "/// entry the edge's first adjacent face, the face `chamferAsymmetric` defaults to.",
            "template <typename Resolve>",
            "static std::vector<ChamferEdge> chamferEdges(const TopoDS_Shape& solid,",
            "                                             const std::vector<uint32_t>& edgeIds,",
            "                                             const std::vector<uint32_t>& referenceFaceIds,",
            "                                             const std::vector<double>& distances,",
            "                                             const std::vector<double>& seconds, bool byAngle,",
            "                                             const char* op, Resolve resolve) {",
            "    if (edgeIds.empty()) {",
            "        throw std::runtime_error(std::string(op) + \": no edges given\");",
            "    }",
            "    if (distances.size() != edgeIds.size() || seconds.size() != edgeIds.size() ||",
            "        (!referenceFaceIds.empty() && referenceFaceIds.size() != edgeIds.size())) {",
            "        throw std::runtime_error(std::string(op) +",
            "                                 \": per-edge arrays need one entry per edge \"",
            "                                 \"(referenceFaceIds may be empty)\");",
            "    }",
            "    NCollection_IndexedDataMap<TopoDS_Shape, NCollection_List<TopoDS_Shape>,",
            "                               TopTools_ShapeMapHasher>",
            "        edgeFaces;",
            "    TopExp::MapShapesAndAncestors(solid, TopAbs_EDGE, TopAbs_FACE, edgeFaces);",
            "    std::vector<ChamferEdge> result;",
            "    result.reserve(edgeIds.size());",
            "    for (size_t i = 0; i < edgeIds.size(); ++i) {",
            "        const double distance = distances[i];",
            "        const double second = seconds[i];",
            "        if (!(distance > 0.0 && std::isfinite(distance)) ||",
            "            (!byAngle && !(second > 0.0 && std::isfinite(second)))) {",
            "            throw std::runtime_error(std::string(op) +",
            "                                     \": every distance must be positive and finite\");",
            "        }",
            "        if (byAngle && !(second > 0.0 && second < M_PI / 2)) {",
            "            throw std::runtime_error(std::string(op) +",
            "                                     \": every angle must lie strictly between 0 and 90 degrees\");",
            "        }",
            "        const TopoDS_Edge edge = TopoDS::Edge(resolve(edgeIds[i]));",
            "        const int index = edgeFaces.FindIndex(edge);",
            "        if (index == 0) {",
            "            throw std::runtime_error(std::string(op) + \": edge \" + std::to_string(edgeIds[i]) +",
            "                                     \" is not on the solid\");",
            "        }",
            "        const NCollection_List<TopoDS_Shape>& adjacent = edgeFaces(index);",
            "        const uint32_t faceId = referenceFaceIds.empty() ? 0 : referenceFaceIds[i];",
            "        TopoDS_Face face;",
            "        if (faceId == 0) {",
            "            face = TopoDS::Face(adjacent.First());",
            "        } else {",
            "            // Keep the solid's own instance of the face: its orientation tells",
            "            // which side of a contour it lies on (see chamferSide).",
            "            const TopoDS_Shape& given = resolve(faceId);",
            "            for (const TopoDS_Shape& candidate : adjacent) {",
            "                if (candidate.IsSame(given)) face = TopoDS::Face(candidate);",
            "            }",
            "            if (face.IsNull()) {",
            "                throw std::runtime_error(std::string(op) + \": reference face \" +",
            "                                         std::to_string(faceId) + \" is not adjacent to edge \" +",
            "                                         std::to_string(edgeIds[i]));",
            "            }",
            "        }",
            "        result.push_back({edge, face, distance, second, byAngle, faceId != 0});",
            "    }",
            "    return result;",
            "}",
            "",
            "/// `BRepFilletAPI_MakeChamfer` keeps its `ChFi3d` builder private, so a chamfer",
            "/// that failed is rebuilt with `ChFi3d_ChBuilder` to read which contours failed.",
            "/// Only the failure path pays for the second build.",
            "static std::string chamferEdgesFailure(const TopoDS_Shape& solid,",
            "                                       const std::vector<uint32_t>& edgeIds,",
            "                                       const std::vector<ChamferEdge>& specs, const char* op) {",
            "    std::vector<TopoDS_Edge> edges;",
            "    edges.reserve(specs.size());",
            "    for (const ChamferEdge& spec : specs) edges.push_back(spec.edge);",
            "    try {",
            "        ChFi3d_ChBuilder builder(solid);",
            "        for (const ChamferEdge& spec : specs) addChamferEdge(builder, spec);",
            "        builder.Compute();",
            "        std::vector<int> faulty;",
            "        for (int i = 1; i <= builder.NbFaultyContours(); ++i) {",
            "            faulty.push_back(builder.FaultyContour(i));",
            "        }",
            "        return localOperationFailure(",
            "            op, edgeIds, edges, faulty,",
            "            [&](const TopoDS_Edge& e) { return builder.Contains(e); });",
            "    } catch (const Standard_Failure&) {",
            "        return std::string(op) + \": operation failed\";",
            "    }",
            "}",
            "",
            "static std::string chamferFailure(const TopoDS_Shape& solid, double distance,",
            "                                  const std::vector<uint32_t>& edgeIds,",
            "                                  const std::vector<TopoDS_Edge>& edges, const char* op) {",
            "    std::vector<ChamferEdge> specs;",
            "    specs.reserve(edges.size());",
            "    for (const TopoDS_Edge& edge : edges) {",
            "        specs.push_back({edge, TopoDS_Face(), distance, distance, false, false});",
            "    }",
            "    return chamferEdgesFailure(solid, edgeIds, specs, op);",
            "}",
        ] {
            let _ = writeln!(buf, "{line}");
        }
        let _ = writeln!(buf);
    }

    if needs_unwrap {
        for line in [
            "/// Unwrap a singleton compound: if `shape` is a Compound holding exactly one",
            "/// Solid, return that Solid.",
            "///",
            "/// `BRepFilletAPI_MakeFillet`/`MakeChamfer` wrap their result in a Compound even",
            "/// for single-solid input. A later call that expects a Solid then fails in the",
            "/// `TopoDS::Solid(...)` cast with Standard_TypeMismatch, which surfaces as a WASM",
            "/// trap -- so chaining two fillets cannot work. Restoring the Solid type here",
            "/// makes chaining behave as it does through OCP's direct pybind11 binding.",
            "static TopoDS_Shape unwrapSingletonSolid(const TopoDS_Shape& shape) {",
            "    if (shape.IsNull() || shape.ShapeType() != TopAbs_COMPOUND) return shape;",
            "    TopoDS_Shape onlySolid;",
            "    int count = 0;",
            "    for (TopExp_Explorer exp(shape, TopAbs_SOLID); exp.More(); exp.Next()) {",
            "        onlySolid = exp.Current();",
            "        if (++count > 1) return shape;  // multiple solids: keep the compound",
            "    }",
            "    return count == 1 ? onlySolid : shape;",
            "}",
        ] {
            let _ = writeln!(buf, "{line}");
        }
        let _ = writeln!(buf);

        for line in [
            "static bool isSolidResult(const TopoDS_Shape& shape) {",
            "    return BRepCheck_Analyzer(shape, false).IsValid() &&",
            "           TopExp_Explorer(shape, TopAbs_SOLID).More();",
            "}",
            "",
            "/// A tolerance says how far an edge may sit from its faces, and OCCT's checks pass",
            "/// anything within it. Broken blends have come out with tolerances wider than the body.",
            "/// On random fused discs, results with one over a tenth of the body's diagonal almost",
            "/// always meshed open or with the wrong volume, and almost none under 3% did.",
            "static bool hasSaneTolerances(const TopoDS_Shape& result, const TopoDS_Shape& input) {",
            "    const auto widest = [](const TopoDS_Shape& shape) {",
            "        return std::max(BRep_Tool::MaxTolerance(shape, TopAbs_VERTEX),",
            "                        BRep_Tool::MaxTolerance(shape, TopAbs_EDGE));",
            "    };",
            "    const double found = widest(result);",
            "    Bnd_Box box;",
            "    // From the geometry: a mesh on the input must not move the limit.",
            "    BRepBndLib::Add(input, box, false);",
            "    return found <= std::max(0.05 * std::sqrt(box.SquareExtent()), 2.0 * widest(input));",
            "}",
            "",
            "/// `BRepCheck_Analyzer` in full, geometry included. Some blends on imported curved",
            "/// models have correct geometry and fail it only on tolerances that are too small, so a",
            "/// copy whose tolerances are brought up to date gets a second try.",
            "static bool passesFullCheck(const TopoDS_Shape& result, const TopoDS_Shape& input) {",
            "    if (BRepCheck_Analyzer(result).IsValid()) return true;",
            "    BRepBuilderAPI_Copy copy(result);",
            "    BRepLib::SameParameter(copy.Shape(), Precision::Confusion(), true);",
            "    return hasSaneTolerances(copy.Shape(), input) &&",
            "           BRepCheck_Analyzer(copy.Shape()).IsValid();",
            "}",
            "",
            "/// Validate a fillet/chamfer result, repairing when allowed.",
            "///",
            "/// `BRepFilletAPI_MakeFillet`/`MakeChamfer` can report `IsDone()` for a result that is",
            "/// not a solid body: an open shell where a blend runs off an edge (#300), or a closed",
            "/// shell whose surfaces and curves do not fit (#551: a torus face over parameters near",
            "/// 1e21, with a negative volume, that took minutes to mesh).",
            "///",
            "/// When `repair`, a result that fails the topology check goes through `ShapeFix_Shape`.",
            "/// Its output must pass the same tests: it has made broken blends pass the full check,",
            "/// with tolerances wide enough to hide the defect. History-returning variants pass",
            "/// `repair == false`: a repair would desync the face maps buildEvolution reads. The",
            "/// tolerance update runs on a copy for the same reason, and so the input never changes.",
            "///",
            "/// For an input that fails the full check itself, the topology check and sane",
            "/// tolerances are enough: the full check cannot tell a new defect from an old one.",
            "///",
            "/// The result must also still hold a solid. Past the size a body can take,",
            "/// `ShapeFix_Shape` can turn the open result into a compound that checks",
            "/// valid but holds no solid, with a volume larger than the input's.",
            "static TopoDS_Shape validateFilletResult(const TopoDS_Shape& shape,",
            "                                         const TopoDS_Shape& input, const char* op,",
            "                                         bool repair) {",
            "    if (shape.IsNull()) return shape;",
            "    // The usual case, at the cost of one analyzer pass.",
            "    if (TopExp_Explorer(shape, TopAbs_SOLID).More() && BRepCheck_Analyzer(shape).IsValid() &&",
            "        hasSaneTolerances(shape, input)) {",
            "        return shape;",
            "    }",
            "    TopoDS_Shape result = shape;",
            "    if (repair && !isSolidResult(result)) {",
            "        ShapeFix_Shape fixer(shape);",
            "        fixer.Perform();",
            "        result = fixer.Shape();",
            "    }",
            "    if (!result.IsNull() && isSolidResult(result) && hasSaneTolerances(result, input) &&",
            "        (passesFullCheck(result, input) || !BRepCheck_Analyzer(input).IsValid())) {",
            "        return result;",
            "    }",
            "    throw std::runtime_error(std::string(op) + \": produced an invalid solid\");",
            "}",
        ] {
            let _ = writeln!(buf, "{line}");
        }
        let _ = writeln!(buf);

        if any_body_calls(methods, "buildFillet(") {
            emit_fillet_build(buf);
        }
    }

    if needs_evolution {
        for line in [
            "/// One kind of input sub-shape's history, by hash and by position.",
            "struct EvolutionLists {",
            "    std::vector<int> modified, generated, deleted;",
            "    std::vector<int> modifiedIndexed, generatedIndexed, deletedIndexed;",
            "};",
            "",
            "/// Append the Modified/Generated/Deleted history of `inputShape` to `evo`: its",
            "/// faces whose hash is in `tracked`, and all of its edges. `result` is the result's",
            "/// topology index, by which the indexed lists name its sub-shapes. The input is",
            "/// numbered after the ones already appended.",
            "///",
            "/// Edge history is best effort. A maker that fails while answering for an edge",
            "/// leaves this input's edge lists empty rather than failing the operation.",
            "static void appendEvolution(EvolutionData& evo, BRepBuilderAPI_MakeShape& maker,",
            "                            const TopoDS_Shape& inputShape, TopologyIndex& result,",
            "                            const std::unordered_set<int>& tracked, int hashUpperBound) {",
            "    requireHashUpperBound(hashUpperBound);",
            "    auto hashShape = [&](const TopoDS_Shape& s) -> int {",
            "        return static_cast<int>(TopTools_ShapeMapHasher{}(s) % static_cast<size_t>(hashUpperBound));",
            "    };",
            "    const int input = static_cast<int>(evo.inputShapes.size() / 3);",
            "    auto images = [&](const NCollection_List<TopoDS_Shape>& list, int hash, int position,",
            "                      std::vector<int>& byHash, std::vector<int>& byPosition) {",
            "        if (list.IsEmpty()) {",
            "            return;",
            "        }",
            "        byHash.push_back(hash);",
            "        byHash.push_back(static_cast<int>(list.Size()));",
            "        std::vector<int> held;",
            "        for (auto it = list.begin(); it != list.end(); ++it) {",
            "            byHash.push_back(hashShape(*it));",
            "            const int at = result.positionOf(*it);",
            "            if (at >= 0) {",
            "                held.push_back(static_cast<int>(it->ShapeType()));",
            "                held.push_back(at);",
            "            }",
            "        }",
            "        if (!held.empty()) {",
            "            byPosition.push_back(input);",
            "            byPosition.push_back(position);",
            "            byPosition.push_back(static_cast<int>(held.size() / 2));",
            "            byPosition.insert(byPosition.end(), held.begin(), held.end());",
            "        }",
            "    };",
            "    // Modified and Generated can answer through one list the maker reuses, so each",
            "    // list is read before the next call.",
            "    auto record = [&](const TopoDS_Shape& s, int hash, int position, EvolutionLists& lists) {",
            "        images(maker.Modified(s), hash, position, lists.modified, lists.modifiedIndexed);",
            "        images(maker.Generated(s), hash, position, lists.generated, lists.generatedIndexed);",
            "        if (maker.IsDeleted(s)) {",
            "            lists.deleted.push_back(hash);",
            "            lists.deletedIndexed.push_back(input);",
            "            lists.deletedIndexed.push_back(position);",
            "        }",
            "    };",
            "    auto append = [](std::vector<int>& to, const std::vector<int>& from) {",
            "        to.insert(to.end(), from.begin(), from.end());",
            "    };",
            "",
            "    // The input's sub-shapes in position order, each once, where an explorer visits",
            "    // one once per parent.",
            "    TopologyIndex inputIndex(inputShape);",
            "    const TopologyIndex::Map& faces = inputIndex.of(TopAbs_FACE);",
            "    const TopologyIndex::Map& edges = inputIndex.of(TopAbs_EDGE);",
            "    evo.inputShapes.push_back(hashShape(inputShape));",
            "    evo.inputShapes.push_back(faces.Extent());",
            "    evo.inputShapes.push_back(edges.Extent());",
            "    evo.resultCounts = {result.count(TopAbs_FACE), result.count(TopAbs_EDGE)};",
            "",
            "    EvolutionLists faceLists;",
            "    for (int i = 1; i <= faces.Extent(); ++i) {",
            "        const auto& face = faces.FindKey(i);",
            "        int faceHash = hashShape(face);",
            "        if (tracked.count(faceHash) == 0)",
            "            continue;",
            "        record(face, faceHash, i - 1, faceLists);",
            "    }",
            "    append(evo.modified, faceLists.modified);",
            "    append(evo.generated, faceLists.generated);",
            "    append(evo.deleted, faceLists.deleted);",
            "    append(evo.modifiedIndexed, faceLists.modifiedIndexed);",
            "    append(evo.generatedIndexed, faceLists.generatedIndexed);",
            "    append(evo.deletedIndexed, faceLists.deletedIndexed);",
            "",
            "    EvolutionLists edgeLists;",
            "    try {",
            "        for (int i = 1; i <= edges.Extent(); ++i) {",
            "            const auto& edge = edges.FindKey(i);",
            "            record(edge, hashShape(edge), i - 1, edgeLists);",
            "        }",
            "    } catch (const Standard_Failure&) {",
            "        return;",
            "    }",
            "    append(evo.edgeModified, edgeLists.modified);",
            "    append(evo.edgeGenerated, edgeLists.generated);",
            "    append(evo.edgeDeleted, edgeLists.deleted);",
            "    append(evo.edgeModifiedIndexed, edgeLists.modifiedIndexed);",
            "    append(evo.edgeGeneratedIndexed, edgeLists.generatedIndexed);",
            "    append(evo.edgeDeletedIndexed, edgeLists.deletedIndexed);",
            "}",
            "",
            "/// Build evolution data by tracking Modified/Generated/Deleted faces and edges of",
            "/// `inputShapes`, numbered in that order, into `result`.",
            "static EvolutionData buildEvolution(BRepBuilderAPI_MakeShape& maker, uint32_t resultId,",
            "                                    const TopoDS_Shape& result,",
            "                                    std::initializer_list<TopoDS_Shape> inputShapes,",
            "                                    const std::vector<int>& inputFaceHashes, int hashUpperBound) {",
            "    EvolutionData evo;",
            "    evo.resultId = resultId;",
            "    std::unordered_set<int> tracked(inputFaceHashes.begin(), inputFaceHashes.end());",
            "    TopologyIndex positions(result);",
            "    for (const TopoDS_Shape& inputShape : inputShapes) {",
            "        appendEvolution(evo, maker, inputShape, positions, tracked, hashUpperBound);",
            "    }",
            "    return evo;",
            "}",
        ] {
            let _ = writeln!(buf, "{line}");
        }
        let _ = writeln!(buf);
    }

    emit_sweep_helpers(buf, methods);
}

/// Emit the helpers behind the sweeps' history, each only if a method body calls it.
#[allow(clippy::too_many_lines)]
fn emit_sweep_helpers(buf: &mut String, methods: &[&MethodSpec]) {
    if any_body_calls(methods, "buildSweep(") {
        for line in [
            "/// The controls `sweepFull` and `sweepWithHistory` share. 0 or null leaves a control",
            "/// at OCCT's default.",
            "struct SweepSetup {",
            "    int mode = 0;",
            "    double upX = 0.0;",
            "    double upY = 0.0;",
            "    double upZ = 1.0;",
            "    const TopoDS_Shape* auxSpine = nullptr;",
            "    bool curvilinearEquivalence = false;",
            "    int guideContact = 0;",
            "    int transitionMode = 0;",
            "    bool withContact = false;",
            "    bool withCorrection = false;",
            "    double tol3d = 0.0;",
            "    double boundTol = 0.0;",
            "    double tolAngular = 0.0;",
            "    const TopoDS_Shape* support = nullptr;",
            "    int maxDegree = 0;",
            "    int maxSegments = 0;",
            "    int lawKind = 0;",
            "    double lawLength = 0.0;",
            "    double lawEndFactor = 1.0;",
            "};",
            "",
            "/// lawKind 1 is Law_Linear and 2 is Law_S, each set over [0,1] from lawLength to",
            "/// lawEndFactor. SetLaw replaces Add rather than supplementing it (OCCT warns the two",
            "/// should not be combined), so it carries the same contact and correction flags.",
            "static void buildSweep(BRepOffsetAPI_MakePipeShell& maker, const TopoDS_Shape& profile,",
            "                       const SweepSetup& setup, const std::string& op) {",
            "    if (setup.support != nullptr) {",
            "        if (!maker.SetMode(*setup.support)) {",
            "            throw std::runtime_error(",
            "                op + \": the support shape is not a valid spine support. It must contain the \"",
            "                     \"spine and supply the surface the sweep follows.\");",
            "        }",
            "    } else {",
            "        switch (setup.mode) {",
            "        case 0:",
            "            maker.SetMode(Standard_False);",
            "            break;",
            "        case 1:",
            "            maker.SetMode(Standard_True);",
            "            break;",
            "        case 2:",
            "            maker.SetMode(gp_Dir(setup.upX, setup.upY, setup.upZ));",
            "            break;",
            "        case 3: {",
            "            BRepFill_TypeOfContact contact;",
            "            switch (setup.guideContact) {",
            "            case 0:",
            "                contact = BRepFill_NoContact;",
            "                break;",
            "            case 1:",
            "                contact = BRepFill_Contact;",
            "                break;",
            "            case 2:",
            "                contact = BRepFill_ContactOnBorder;",
            "                break;",
            "            default:",
            "                throw std::runtime_error(op + \": invalid contact mode\");",
            "            }",
            "            maker.SetMode(TopoDS::Wire(*setup.auxSpine), setup.curvilinearEquivalence, contact);",
            "            break;",
            "        }",
            "        case 4:",
            "            maker.SetMode(gp::XOY());",
            "            break;",
            "        default:",
            "            throw std::runtime_error(op + \": invalid mode\");",
            "        }",
            "    }",
            "    if (setup.transitionMode < 0 || setup.transitionMode > 2) {",
            "        throw std::runtime_error(op + \": invalid transition mode\");",
            "    }",
            "    maker.SetTransitionMode(static_cast<BRepBuilderAPI_TransitionMode>(setup.transitionMode));",
            "    if (setup.tol3d > 0.0 || setup.boundTol > 0.0 || setup.tolAngular > 0.0) {",
            "        maker.SetTolerance(setup.tol3d > 0.0 ? setup.tol3d : 1.0e-4,",
            "                           setup.boundTol > 0.0 ? setup.boundTol : 1.0e-4,",
            "                           setup.tolAngular > 0.0 ? setup.tolAngular : 1.0e-2);",
            "    }",
            "    if (setup.maxDegree > 0) {",
            "        maker.SetMaxDegree(setup.maxDegree);",
            "    }",
            "    // maxSegments is only a ceiling on the spans OCCT may use, so one that would overflow",
            "    // its buffer is lowered rather than refused. OCCT's default of 100 is lowered too,",
            "    // for a profile with enough poles to overflow even that.",
            "    const int ceiling = sweepSegmentLimit(profile);",
            "    const int spans = setup.maxSegments > 0 ? setup.maxSegments : 100;",
            "    if (setup.maxSegments > 0 || ceiling < spans) {",
            "        maker.SetMaxSegments(std::min(spans, ceiling));",
            "    }",
            "    if (setup.lawKind == 0) {",
            "        maker.Add(profile, setup.withContact, setup.withCorrection);",
            "    } else if (setup.lawKind == 1) {",
            "        Handle(Law_Linear) law = new Law_Linear();",
            "        law->Set(0.0, 1.0, setup.lawLength, setup.lawEndFactor);",
            "        maker.SetLaw(profile, law, setup.withContact, setup.withCorrection);",
            "    } else if (setup.lawKind == 2) {",
            "        Handle(Law_S) law = new Law_S();",
            "        law->Set(0.0, 1.0, setup.lawLength, setup.lawEndFactor);",
            "        maker.SetLaw(profile, law, setup.withContact, setup.withCorrection);",
            "    } else {",
            "        throw std::runtime_error(op + \": invalid law kind\");",
            "    }",
            "    maker.Build();",
            "    if (!maker.IsDone()) {",
            "        switch (maker.GetStatus()) {",
            "        case BRepBuilderAPI_PlaneNotIntersectGuide:",
            "            throw std::runtime_error(",
            "                op + \": a section plane does not intersect the guide wire. The guide must \"",
            "                     \"span the whole spine and stay close enough to meet every section.\");",
            "        case BRepBuilderAPI_ImpossibleContact:",
            "            throw std::runtime_error(",
            "                op + \": cannot keep the section in contact with the guide wire. The guide \"",
            "                     \"must be close enough to the spine to intersect every section.\");",
            "        default:",
            "            throw std::runtime_error(op + \": operation failed\");",
            "        }",
            "    }",
            "}",
            "",
        ] {
            let _ = writeln!(buf, "{line}");
        }
    }
    if any_body_calls(methods, "appendSweepCaps(") {
        for line in [
            "/// Record the result faces of a sweep's first and last shapes. A maker can name a cap",
            "/// the result does not hold, such as a closed pipe's section, so only the result's",
            "/// faces count. Best effort, like the edge history.",
            "template <class Maker>",
            "static void appendSweepCaps(EvolutionData& evo, Maker& maker, const TopoDS_Shape& result,",
            "                            int hashUpperBound) {",
            "    TopologyIndex index(result);",
            "    const TopologyIndex::Map& faces = index.of(TopAbs_FACE);",
            "    auto capFaces = [&](const TopoDS_Shape& cap, std::vector<int>& hashes,",
            "                        std::vector<int>& positions) {",
            "        if (cap.IsNull()) {",
            "            return;",
            "        }",
            "        for (TopExp_Explorer ex(cap, TopAbs_FACE); ex.More(); ex.Next()) {",
            "            const int at = faces.FindIndex(ex.Current());",
            "            if (at > 0) {",
            "                hashes.push_back(static_cast<int>(TopTools_ShapeMapHasher{}(ex.Current()) %",
            "                                                  static_cast<size_t>(hashUpperBound)));",
            "                positions.push_back(at - 1);",
            "            }",
            "        }",
            "    };",
            "    try {",
            "        std::vector<int> first, last, firstAt, lastAt;",
            "        capFaces(maker.FirstShape(), first, firstAt);",
            "        capFaces(maker.LastShape(), last, lastAt);",
            "        evo.firstShape = std::move(first);",
            "        evo.lastShape = std::move(last);",
            "        evo.firstShapeIndexed = std::move(firstAt);",
            "        evo.lastShapeIndexed = std::move(lastAt);",
            "    } catch (const Standard_Failure&) {",
            "    }",
            "}",
            "",
        ] {
            let _ = writeln!(buf, "{line}");
        }
    }
    if any_body_calls(methods, "appendSpineGenerated(") {
        for line in [
            "/// Record the faces each spine edge and profile edge sweep into together.",
            "/// `facesOf(spineEdge, profileEdge)` names them. Best effort, like the edge history.",
            "template <class FacesOf>",
            "static void appendSpineGenerated(EvolutionData& evo, const TopoDS_Shape& spine,",
            "                                 const TopoDS_Shape& profile, const TopoDS_Shape& result,",
            "                                 int hashUpperBound, FacesOf facesOf) {",
            "    auto hashShape = [&](const TopoDS_Shape& s) -> int {",
            "        return static_cast<int>(TopTools_ShapeMapHasher{}(s) % static_cast<size_t>(hashUpperBound));",
            "    };",
            "    TopologyIndex resultIndex(result), spineIndex(spine), profileIndex(profile);",
            "    const TopologyIndex::Map& faces = resultIndex.of(TopAbs_FACE);",
            "    const TopologyIndex::Map& spineEdges = spineIndex.of(TopAbs_EDGE);",
            "    const TopologyIndex::Map& profileEdges = profileIndex.of(TopAbs_EDGE);",
            "    std::vector<int> generated, generatedAt;",
            "    try {",
            "        for (int i = 1; i <= spineEdges.Extent(); ++i) {",
            "            for (int j = 1; j <= profileEdges.Extent(); ++j) {",
            "                std::vector<int> hashes, positions;",
            "                for (const TopoDS_Shape& face : facesOf(spineEdges.FindKey(i), profileEdges.FindKey(j))) {",
            "                    const int at = faces.FindIndex(face);",
            "                    if (at > 0) {",
            "                        hashes.push_back(hashShape(face));",
            "                        positions.push_back(at - 1);",
            "                    }",
            "                }",
            "                if (hashes.empty()) {",
            "                    continue;",
            "                }",
            "                generated.push_back(hashShape(spineEdges.FindKey(i)));",
            "                generated.push_back(hashShape(profileEdges.FindKey(j)));",
            "                generated.push_back(static_cast<int>(hashes.size()));",
            "                generated.insert(generated.end(), hashes.begin(), hashes.end());",
            "                generatedAt.push_back(i - 1);",
            "                generatedAt.push_back(j - 1);",
            "                generatedAt.push_back(static_cast<int>(positions.size()));",
            "                generatedAt.insert(generatedAt.end(), positions.begin(), positions.end());",
            "            }",
            "        }",
            "    } catch (const Standard_Failure&) {",
            "        return;",
            "    }",
            "    evo.spineGenerated = std::move(generated);",
            "    evo.spineGeneratedIndexed = std::move(generatedAt);",
            "}",
            "",
        ] {
            let _ = writeln!(buf, "{line}");
        }
    }
    if any_body_calls(methods, "RevolHistory ") {
        for line in [
            "/// BRepPrimAPI_MakeRevol::Generated asks BRepSweep_Revol::IsUsed first, which on a full",
            "/// revolve is false for an edge sweeping a planar face (it has no seam to use the edge)",
            "/// and for the profile face itself, though the sweep built them and the result holds",
            "/// them. This asks the sweep directly.",
            "class RevolHistory : public BRepBuilderAPI_MakeShape {",
            "  public:",
            "    RevolHistory(BRepPrimAPI_MakeRevol& maker, const TopoDS_Shape& result)",
            "        : maker_(maker), revol_(const_cast<BRepSweep_Revol&>(maker.Revol())) {",
            "        TopExp::MapShapes(result, resultShapes_);",
            "    }",
            "    const NCollection_List<TopoDS_Shape>& Generated(const TopoDS_Shape& s) override {",
            "        const NCollection_List<TopoDS_Shape>& generated = maker_.Generated(s);",
            "        if (!generated.IsEmpty()) {",
            "            return generated;",
            "        }",
            "        myGenerated.Clear();",
            "        const TopoDS_Shape swept = revol_.Shape(s);",
            "        if (!swept.IsNull() && resultShapes_.Contains(swept)) {",
            "            myGenerated.Append(swept);",
            "        }",
            "        return myGenerated;",
            "    }",
            "    bool IsDeleted(const TopoDS_Shape& s) override {",
            "        return maker_.IsDeleted(s) && Generated(s).IsEmpty();",
            "    }",
            "",
            "  private:",
            "    BRepPrimAPI_MakeRevol& maker_;",
            "    BRepSweep_Revol& revol_;",
            "    NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher> resultShapes_;",
            "};",
            "",
        ] {
            let _ = writeln!(buf, "{line}");
        }
    }
    if any_body_calls(methods, "PipeHistory ") {
        for line in [
            "/// BRepFill_Pipe keeps Generated lists for a wire's edges only, so a bare edge profile,",
            "/// alone or in a compound, answers from its face along each spine edge instead.",
            "class PipeHistory : public BRepBuilderAPI_MakeShape {",
            "  public:",
            "    PipeHistory(BRepOffsetAPI_MakePipe& maker, const TopoDS_Shape& spine) : maker_(maker) {",
            "        TopExp::MapShapes(spine, TopAbs_EDGE, spineEdges_);",
            "    }",
            "    const NCollection_List<TopoDS_Shape>& Generated(const TopoDS_Shape& s) override {",
            "        const NCollection_List<TopoDS_Shape>& generated = maker_.Generated(s);",
            "        if (!generated.IsEmpty() || s.ShapeType() != TopAbs_EDGE) {",
            "            return generated;",
            "        }",
            "        myGenerated.Clear();",
            "        for (int i = 1; i <= spineEdges_.Extent(); ++i) {",
            "            const TopoDS_Shape face = maker_.Generated(spineEdges_.FindKey(i), s);",
            "            if (!face.IsNull()) {",
            "                myGenerated.Append(face);",
            "            }",
            "        }",
            "        return myGenerated;",
            "    }",
            "",
            "  private:",
            "    BRepOffsetAPI_MakePipe& maker_;",
            "    NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher> spineEdges_;",
            "};",
            "",
        ] {
            let _ = writeln!(buf, "{line}");
        }
    }
    if any_body_calls(methods, "HistoryMaker ") || any_body_calls(methods, "filletEvolution(") {
        for line in [
            "/// Presents a BRepTools_History as a maker, so `buildEvolution` can read it.",
            "class HistoryMaker : public BRepBuilderAPI_MakeShape {",
            "  public:",
            "    explicit HistoryMaker(const Handle(BRepTools_History)& history) : history_(history) {}",
            "    const NCollection_List<TopoDS_Shape>& Generated(const TopoDS_Shape& s) override {",
            "        return history_->Generated(s);",
            "    }",
            "    const NCollection_List<TopoDS_Shape>& Modified(const TopoDS_Shape& s) override {",
            "        return history_->Modified(s);",
            "    }",
            "    bool IsDeleted(const TopoDS_Shape& s) override { return history_->IsRemoved(s); }",
            "",
            "  private:",
            "    Handle(BRepTools_History) history_;",
            "};",
            "",
        ] {
            let _ = writeln!(buf, "{line}");
        }
    }
    if any_body_calls(methods, "filletEvolution(") {
        for line in [
            "/// The history of a fillet of `base`, which `mergeFlatEdges` made from `solid`.",
            "static EvolutionData filletEvolution(BRepFilletAPI_MakeFillet& maker, const FilletBase& base,",
            "                                     const TopoDS_Shape& solid, uint32_t resultId,",
            "                                     const TopoDS_Shape& result,",
            "                                     const std::vector<int>& inputFaceHashes,",
            "                                     int hashUpperBound) {",
            "    if (base.history.IsNull()) {",
            "        return buildEvolution(maker, resultId, result, {solid}, inputFaceHashes, hashUpperBound);",
            "    }",
            "    NCollection_List<TopoDS_Shape> arguments;",
            "    arguments.Append(base.solid);",
            "    base.history->Merge(new BRepTools_History(arguments, maker));",
            "    HistoryMaker whole(base.history);",
            "    return buildEvolution(whole, resultId, result, {solid}, inputFaceHashes, hashUpperBound);",
            "}",
            "",
        ] {
            let _ = writeln!(buf, "{line}");
        }
    }
}

/// Generate the contents of `facade/generated/kernel.cpp`.
#[allow(clippy::too_many_lines)]
pub fn emit_kernel(methods: &[&MethodSpec]) -> String {
    let mut buf = String::with_capacity(4096);

    // Header.
    let _ = writeln!(
        buf,
        "// AUTO-GENERATED by cargo xtask codegen -- DO NOT EDIT"
    );
    let _ = writeln!(buf);
    let _ = writeln!(buf, "#include \"occt_kernel.h\"");
    let _ = writeln!(buf, "#include \"on_copies.h\"");
    let _ = writeln!(buf);

    // OCCT includes.
    let includes = collect_includes(methods);
    for inc in &includes {
        let _ = writeln!(buf, "#include <{inc}>");
    }
    let _ = writeln!(buf);

    // Standard C++ includes.
    let _ = writeln!(buf, "#include <algorithm>");
    let _ = writeln!(buf, "#include <cmath>");
    let _ = writeln!(buf, "#include <cstdio>");
    let _ = writeln!(buf, "#include <cstdlib>");
    let _ = writeln!(buf, "#include <fstream>");
    let _ = writeln!(buf, "#include <iomanip>");
    let _ = writeln!(buf, "#include <memory>");
    let _ = writeln!(buf, "#include <set>");
    let _ = writeln!(buf, "#include <unordered_set>");
    let _ = writeln!(buf, "#include <sstream>");
    let _ = writeln!(buf, "#include <stdexcept>");
    let _ = writeln!(buf, "#include <string>");
    let _ = writeln!(buf, "#include <vector>");
    let _ = writeln!(buf);

    // Emit helper functions needed by generated methods.
    emit_helper_functions(&mut buf, methods);

    // Methods grouped by category.
    let groups = group_by_category(methods);
    for (i, (category, specs)) in groups.iter().enumerate() {
        let _ = writeln!(buf, "// === {category} ===");
        let _ = writeln!(buf);

        for spec in specs {
            match spec.kind {
                MethodKind::SimpleShape => emit_simple_shape(&mut buf, spec),
                MethodKind::BooleanOp => emit_boolean_op(&mut buf, spec),
                MethodKind::FilletLike => emit_fillet_like(&mut buf, spec),
                MethodKind::SetupShape => emit_setup_shape(&mut buf, spec),
                MethodKind::CustomBody => emit_custom_body(&mut buf, spec),
                MethodKind::CustomBodyRaw => emit_custom_body_raw(&mut buf, spec),
                MethodKind::Skip => {}
            }
            let _ = writeln!(buf);
        }

        // Blank line between category groups, but not after the last one.
        if i + 1 < groups.len() {
            // Already have a trailing newline from the last method.
        }
    }

    // Trim trailing whitespace.
    buf.trim_end().to_owned() + "\n"
}

/// Bind a `ReturnType::Bytes` method through a lambda that copies the bytes
/// into a fresh `Uint8Array`. Binding the member directly would hand Embind a
/// `std::string`, which it decodes as UTF-8 and so mangles every byte >= 0x80.
fn emit_bytes_binding(buf: &mut String, spec: &MethodSpec) {
    let name = spec.name;
    let params = param_list(spec.params);
    let args = spec
        .params
        .iter()
        .map(|p| p.name())
        .collect::<Vec<_>>()
        .join(", ");
    let _ = writeln!(
        buf,
        "        .function(\"{name}\", +[](OcctKernel& kernel, {params}) {{"
    );
    let _ = writeln!(
        buf,
        "            const std::string bytes = kernel.{name}({args});"
    );
    let _ = writeln!(
        buf,
        "            return val::global(\"Uint8Array\").new_(typed_memory_view("
    );
    let _ = writeln!(
        buf,
        "                bytes.size(), reinterpret_cast<const uint8_t*>(bytes.data())));"
    );
    let _ = writeln!(buf, "        }})");
}

/// Close an Embind chain: replace the trailing `)\n` with `);\n`.
fn close_embind_chain(buf: &mut String) {
    assert!(
        buf.ends_with(")\n"),
        "the Embind chain must end with `)` and a newline"
    );
    buf.truncate(buf.len() - 1);
    buf.push_str(";\n");
}

/// Generate the contents of `facade/generated/bindings.cpp`.
///
/// This is a real, compilable file that registers all Embind bindings.
#[allow(clippy::too_many_lines)]
pub fn emit_bindings(methods: &[&MethodSpec]) -> String {
    let mut buf = String::with_capacity(4096);

    let _ = writeln!(
        buf,
        "// AUTO-GENERATED by cargo xtask codegen -- DO NOT EDIT"
    );
    let _ = writeln!(buf);
    let _ = writeln!(buf, "#include \"occt_kernel.h\"");
    let _ = writeln!(buf, "#include <cstdint>");
    let _ = writeln!(buf, "#include <emscripten/bind.h>");
    let _ = writeln!(buf);
    let _ = writeln!(buf, "using namespace emscripten;");
    let _ = writeln!(buf);
    let _ = writeln!(buf, "EMSCRIPTEN_BINDINGS(occt_wasm) {{");

    // Vector types. Each is given a dataPtr() returning the address of its
    // contiguous storage, so JS can read large results through one typed-array
    // view over the heap instead of N per-element get() boundary crossings.
    let _ = writeln!(buf, "    // Vector types");
    for (cpp_ty, js_name) in [
        ("uint32_t", "VectorUint32"),
        ("double", "VectorDouble"),
        ("int", "VectorInt"),
    ] {
        let _ = writeln!(buf, "    register_vector<{cpp_ty}>(\"{js_name}\")");
        let _ = writeln!(
            buf,
            "        .function(\"dataPtr\", +[](const std::vector<{cpp_ty}>& v) {{"
        );
        // unsigned int (not int): a heap address above 2 GB would become a
        // negative JS number, and slice(negativeStart) silently wraps instead
        // of throwing. Bit-identical on wasm32, but unambiguous.
        let _ = writeln!(
            buf,
            "            return static_cast<unsigned int>(reinterpret_cast<uintptr_t>(v.data()));"
        );
        let _ = writeln!(buf, "        }});");
    }
    let _ = writeln!(buf);

    // Struct registrations (static boilerplate)
    let _ = writeln!(buf, "    // MeshData");
    let _ = writeln!(buf, "    class_<MeshData>(\"MeshData\")");
    let _ = writeln!(
        buf,
        "        .function(\"getPositionsPtr\", &MeshData::getPositionsPtr)"
    );
    let _ = writeln!(
        buf,
        "        .function(\"getNormalsPtr\", &MeshData::getNormalsPtr)"
    );
    let _ = writeln!(
        buf,
        "        .function(\"getUvsPtr\", &MeshData::getUvsPtr)"
    );
    let _ = writeln!(
        buf,
        "        .function(\"getIndicesPtr\", &MeshData::getIndicesPtr)"
    );
    let _ = writeln!(
        buf,
        "        .property(\"positionCount\", &MeshData::positionCount)"
    );
    let _ = writeln!(buf, "        .property(\"uvCount\", &MeshData::uvCount)");
    let _ = writeln!(
        buf,
        "        .property(\"normalCount\", &MeshData::normalCount)"
    );
    let _ = writeln!(
        buf,
        "        .property(\"indexCount\", &MeshData::indexCount)"
    );
    let _ = writeln!(
        buf,
        "        .function(\"getFaceGroupsPtr\", &MeshData::getFaceGroupsPtr)"
    );
    let _ = writeln!(
        buf,
        "        .function(\"getFaceGroupsIndexedPtr\", &MeshData::getFaceGroupsIndexedPtr)"
    );
    let _ = writeln!(
        buf,
        "        .property(\"faceGroupCount\", &MeshData::faceGroupCount)"
    );
    let _ = writeln!(
        buf,
        "        .property(\"faceGroupsIndexedCount\", &MeshData::faceGroupsIndexedCount);"
    );
    let _ = writeln!(buf);

    let _ = writeln!(buf, "    // MeshBatchData");
    let _ = writeln!(buf, "    class_<MeshBatchData>(\"MeshBatchData\")");
    for field in &[
        "getPositionsPtr",
        "getNormalsPtr",
        "getIndicesPtr",
        "getShapeOffsetsPtr",
    ] {
        let _ = writeln!(
            buf,
            "        .function(\"{field}\", &MeshBatchData::{field})"
        );
    }
    for prop in &["positionCount", "normalCount", "indexCount", "shapeCount"] {
        let _ = writeln!(buf, "        .property(\"{prop}\", &MeshBatchData::{prop})");
    }
    // Last one gets semicolon
    close_embind_chain(&mut buf);
    let _ = writeln!(buf);

    let _ = writeln!(buf, "    // BBoxData");
    let _ = writeln!(buf, "    value_object<BBoxData>(\"BBoxData\")");
    for f in &["xmin", "ymin", "zmin", "xmax", "ymax", "zmax"] {
        let _ = writeln!(buf, "        .field(\"{f}\", &BBoxData::{f})");
    }
    close_embind_chain(&mut buf);
    let _ = writeln!(buf);

    let _ = writeln!(buf, "    // EdgeData");
    let _ = writeln!(buf, "    class_<EdgeData>(\"EdgeData\")");
    let _ = writeln!(
        buf,
        "        .function(\"getPointsPtr\", &EdgeData::getPointsPtr)"
    );
    let _ = writeln!(
        buf,
        "        .function(\"getEdgeGroupsPtr\", &EdgeData::getEdgeGroupsPtr)"
    );
    let _ = writeln!(
        buf,
        "        .function(\"getEdgeGroupsIndexedPtr\", &EdgeData::getEdgeGroupsIndexedPtr)"
    );
    let _ = writeln!(
        buf,
        "        .property(\"pointCount\", &EdgeData::pointCount)"
    );
    let _ = writeln!(
        buf,
        "        .property(\"edgeGroupCount\", &EdgeData::edgeGroupCount)"
    );
    let _ = writeln!(
        buf,
        "        .property(\"edgeGroupsIndexedCount\", &EdgeData::edgeGroupsIndexedCount);"
    );
    let _ = writeln!(buf);

    let _ = writeln!(buf, "    // ProjectionData");
    let _ = writeln!(buf, "    value_object<ProjectionData>(\"ProjectionData\")");
    for f in &[
        "visibleOutline",
        "visibleSmooth",
        "visibleSharp",
        "hiddenOutline",
        "hiddenSmooth",
        "hiddenSharp",
    ] {
        let _ = writeln!(buf, "        .field(\"{f}\", &ProjectionData::{f})");
    }
    close_embind_chain(&mut buf);
    let _ = writeln!(buf);

    let _ = writeln!(buf, "    // NurbsCurveData");
    let _ = writeln!(buf, "    class_<NurbsCurveData>(\"NurbsCurveData\")");
    for prop in &[
        "degree",
        "rational",
        "periodic",
        "knots",
        "multiplicities",
        "poles",
        "weights",
    ] {
        let _ = writeln!(
            buf,
            "        .property(\"{prop}\", &NurbsCurveData::{prop})"
        );
    }
    close_embind_chain(&mut buf);
    let _ = writeln!(buf);

    let _ = writeln!(buf, "    // NurbsSurfaceData");
    let _ = writeln!(buf, "    class_<NurbsSurfaceData>(\"NurbsSurfaceData\")");
    for prop in &[
        "degreeU",
        "degreeV",
        "nbPolesU",
        "nbPolesV",
        "periodicU",
        "periodicV",
        "knotsU",
        "knotsV",
        "multiplicitiesU",
        "multiplicitiesV",
        "poles",
        "weights",
    ] {
        let _ = writeln!(
            buf,
            "        .property(\"{prop}\", &NurbsSurfaceData::{prop})"
        );
    }
    close_embind_chain(&mut buf);
    let _ = writeln!(buf);

    let _ = writeln!(buf, "    // CurveData");
    let _ = writeln!(buf, "    class_<CurveData>(\"CurveData\")");
    for prop in &["kind", "first", "last", "params", "hasBSpline", "bspline"] {
        let _ = writeln!(buf, "        .property(\"{prop}\", &CurveData::{prop})");
    }
    close_embind_chain(&mut buf);
    let _ = writeln!(buf);

    let _ = writeln!(buf, "    // SurfaceData");
    let _ = writeln!(buf, "    class_<SurfaceData>(\"SurfaceData\")");
    for prop in &["kind", "isDirect", "params", "hasBSpline", "bspline"] {
        let _ = writeln!(buf, "        .property(\"{prop}\", &SurfaceData::{prop})");
    }
    close_embind_chain(&mut buf);
    let _ = writeln!(buf);

    let _ = writeln!(buf, "    // EvolutionData");
    let _ = writeln!(buf, "    class_<EvolutionData>(\"EvolutionData\")");
    for prop in &[
        "resultId",
        "modified",
        "generated",
        "deleted",
        "edgeModified",
        "edgeGenerated",
        "edgeDeleted",
        "firstShape",
        "lastShape",
        "spineGenerated",
        "inputShapes",
        "resultCounts",
        "modifiedIndexed",
        "generatedIndexed",
        "deletedIndexed",
        "edgeModifiedIndexed",
        "edgeGeneratedIndexed",
        "edgeDeletedIndexed",
        "firstShapeIndexed",
        "lastShapeIndexed",
        "spineGeneratedIndexed",
    ] {
        let _ = writeln!(buf, "        .property(\"{prop}\", &EvolutionData::{prop})");
    }
    close_embind_chain(&mut buf);
    let _ = writeln!(buf);

    let _ = writeln!(buf, "    // XCAFLabelInfo");
    let _ = writeln!(buf, "    value_object<XCAFLabelInfo>(\"XCAFLabelInfo\")");
    for f in &[
        "labelId",
        "name",
        "hasColor",
        "r",
        "g",
        "b",
        "isAssembly",
        "isComponent",
        "shapeId",
    ] {
        let _ = writeln!(buf, "        .field(\"{f}\", &XCAFLabelInfo::{f})");
    }
    close_embind_chain(&mut buf);
    let _ = writeln!(buf);

    // OcctKernel method bindings — auto-generated from specs
    let _ = writeln!(buf, "    // OcctKernel");
    let _ = writeln!(buf, "    class_<OcctKernel>(\"OcctKernel\")");
    let _ = writeln!(buf, "        .constructor<>()");

    let groups = group_by_category(methods);
    for (category, specs) in &groups {
        let _ = writeln!(buf);
        let _ = writeln!(buf, "        // {category}");
        for spec in specs {
            let name = spec.name;
            if spec.return_type == ReturnType::Bytes {
                emit_bytes_binding(&mut buf, spec);
            } else {
                let _ = writeln!(buf, "        .function(\"{name}\", &OcctKernel::{name})");
            }
        }
    }

    close_embind_chain(&mut buf);

    let _ = writeln!(buf, "}}");

    buf.trim_end().to_owned() + "\n"
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codegen::types::{FacadeParam, MethodKind, MethodSpec, ReturnType};

    static MAKE_BOX: MethodSpec = MethodSpec {
        name: "makeBox",
        kind: MethodKind::SimpleShape,
        params: &[
            FacadeParam::Double("dx"),
            FacadeParam::Double("dy"),
            FacadeParam::Double("dz"),
        ],
        return_type: ReturnType::ShapeId,
        occt_class: "BRepPrimAPI_MakeBox",
        ctor_args: "dx, dy, dz",
        setup_code: "",
        includes: &[],
        category: "Primitives",
    };

    static FUSE: MethodSpec = MethodSpec {
        name: "fuse",
        kind: MethodKind::BooleanOp,
        params: &[FacadeParam::ShapeId("a"), FacadeParam::ShapeId("b")],
        return_type: ReturnType::ShapeId,
        occt_class: "BRepAlgoAPI_Fuse",
        ctor_args: "get(a), get(b)",
        setup_code: "",
        includes: &[],
        category: "Booleans",
    };

    static CHAMFER: MethodSpec = MethodSpec {
        name: "chamfer",
        kind: MethodKind::FilletLike,
        params: &[
            FacadeParam::ShapeId("solidId"),
            FacadeParam::VectorShapeIds("edgeIds"),
            FacadeParam::Double("distance"),
        ],
        return_type: ReturnType::ShapeId,
        occt_class: "BRepFilletAPI_MakeChamfer",
        ctor_args: "TopoDS::Solid(get(solidId))",
        setup_code: "",
        includes: &["TopoDS.hxx"],
        category: "Modeling",
    };

    #[test]
    fn kernel_simple_shape_matches_expected() {
        let methods: Vec<&MethodSpec> = vec![&MAKE_BOX];
        let output = emit_kernel(&methods);

        assert!(output.contains("uint32_t OcctKernel::makeBox(double dx, double dy, double dz)"));
        assert!(output.contains("BRepPrimAPI_MakeBox maker(dx, dy, dz)"));
        assert!(output.contains("maker.Build()"));
        assert!(output.contains("store(maker.Shape())"));
        assert!(output.contains("#include <BRepPrimAPI_MakeBox.hxx>"));
        assert!(output.contains("// === Primitives ==="));
    }

    #[test]
    fn kernel_boolean_op_uses_ctor_args() {
        let methods: Vec<&MethodSpec> = vec![&FUSE];
        let output = emit_kernel(&methods);

        assert!(output.contains("OnCopies<BRepAlgoAPI_Fuse> op;"));
        assert!(output.contains("buildBoolean(op, get(a), get(b));"));
        assert!(output.contains("recoverLostFuse(op, {get(a), get(b)});"));
        assert_eq!(
            output.matches("op.Build();").count(),
            2,
            "only the helper builds, and the retry of a lost fuse"
        );
        assert!(output.contains("static void buildBoolean("));
        assert!(output.contains("static bool isFiniteShape("));
        assert!(output.contains("op.SetUseOBB(allFinite(args) && allFinite(tools));"));
        assert!(output.contains("op.HasErrors()"));
        assert!(output.contains("boolean operation failed"));
    }

    #[test]
    fn kernel_fillet_like_iterates_edges() {
        let methods: Vec<&MethodSpec> = vec![&CHAMFER];
        let output = emit_kernel(&methods);

        assert!(output.contains("for (uint32_t eid : edgeIds)"));
        assert!(output.contains("edges.push_back(TopoDS::Edge(get(eid)));"));
        assert!(output.contains("maker.Add(distance, edges.back());"));
        assert!(output.contains("#include <TopoDS.hxx>"));
    }

    #[test]
    fn kernel_fillet_like_names_faulty_edges() {
        let methods: Vec<&MethodSpec> = vec![&CHAMFER];
        let output = emit_kernel(&methods);

        assert!(output.contains("throw std::runtime_error(chamferFailure("));
        assert!(output.contains("static std::string filletFailure("));
        assert!(output.contains("static std::string chamferFailure("));
        assert!(output.contains("[faulty edges: "));
        assert!(output.contains("#include <ChFi3d_ChBuilder.hxx>"));
    }

    #[test]
    fn kernel_setup_shape_runs_setup_code_before_the_maker() {
        static TRANSLATE: MethodSpec = MethodSpec {
            name: "translate",
            kind: MethodKind::SetupShape,
            params: &[FacadeParam::ShapeId("id"), FacadeParam::Double("dx")],
            return_type: ReturnType::ShapeId,
            occt_class: "BRepBuilderAPI_Transform",
            ctor_args: "get(id), trsf, true",
            setup_code: "gp_Trsf trsf;\ntrsf.SetTranslation(gp_Vec(dx, 0, 0));",
            includes: &["gp_Trsf.hxx"],
            category: "transforms",
        };
        let output = emit_kernel(&[&TRANSLATE]);

        assert!(output.contains(
            "\
uint32_t OcctKernel::translate(uint32_t id, double dx) {
    try {
        requireFinite(\"translate\", {{\"dx\", dx}});
        gp_Trsf trsf;
        trsf.SetTranslation(gp_Vec(dx, 0, 0));
        BRepBuilderAPI_Transform maker(get(id), trsf, true);
        return store(maker.Shape());
    } catch (const Standard_Failure& e) {
        throw std::runtime_error(failureMessage(\"translate\", e));
    }
}"
        ));
        assert!(output.contains("#include <BRepBuilderAPI_Transform.hxx>"));
        assert!(output.contains("#include <gp_Trsf.hxx>"));
    }

    #[test]
    fn history_methods_include_the_class_that_the_helper_takes() {
        static WITH_HISTORY: MethodSpec = MethodSpec {
            name: "fuseWithHistory",
            kind: MethodKind::CustomBody,
            params: &[FacadeParam::ShapeId("a")],
            return_type: ReturnType::EvolutionData,
            occt_class: "",
            ctor_args: "",
            setup_code: "return {};",
            includes: &[],
            category: "evolution",
        };
        let output = emit_kernel(&[&WITH_HISTORY]);

        assert!(
            output.contains("static EvolutionData buildEvolution(BRepBuilderAPI_MakeShape& maker")
        );
        assert!(output.contains("#include <BRepBuilderAPI_MakeShape.hxx>"));
    }

    #[test]
    fn closing_an_embind_chain_ends_the_statement() {
        let mut chain = "        .function(\"fuse\", &OcctKernel::fuse)\n".to_owned();
        close_embind_chain(&mut chain);
        assert_eq!(chain, "        .function(\"fuse\", &OcctKernel::fuse);\n");
    }

    #[test]
    #[should_panic(expected = "the Embind chain must end with `)`")]
    fn closing_an_embind_chain_refuses_another_end() {
        close_embind_chain(&mut "        .function(\"fuse\", &OcctKernel::fuse);\n".to_owned());
    }

    #[test]
    fn bindings_emits_compilable_embind() {
        let methods: Vec<&MethodSpec> = vec![&MAKE_BOX, &FUSE, &CHAMFER];
        let output = emit_bindings(&methods);

        assert!(output.contains("// AUTO-GENERATED by cargo xtask codegen"));
        assert!(output.contains("#include <emscripten/bind.h>"));
        assert!(output.contains("EMSCRIPTEN_BINDINGS(occt_wasm)"));
        assert!(output.contains(".function(\"makeBox\", &OcctKernel::makeBox)"));
        assert!(output.contains(".function(\"fuse\", &OcctKernel::fuse)"));
        assert!(output.contains(".function(\"chamfer\", &OcctKernel::chamfer)"));
        assert!(output.contains("class_<OcctKernel>(\"OcctKernel\")"));
    }

    #[test]
    fn bytes_return_binds_through_a_uint8array_copy() {
        static EXPORT_BYTES: MethodSpec = MethodSpec {
            name: "exportStlBinary",
            kind: MethodKind::CustomBodyRaw,
            params: &[
                FacadeParam::ShapeId("id"),
                FacadeParam::Double("linearDeflection"),
            ],
            return_type: ReturnType::Bytes,
            occt_class: "",
            ctor_args: "",
            setup_code: "return exportStl(id, linearDeflection, false);",
            includes: &[],
            category: "io",
        };
        let bindings = emit_bindings(&[&EXPORT_BYTES]);
        assert!(!bindings.contains("&OcctKernel::exportStlBinary"));
        assert!(bindings.contains(
            ".function(\"exportStlBinary\", +[](OcctKernel& kernel, uint32_t id, double linearDeflection) {"
        ));
        assert!(bindings.contains("kernel.exportStlBinary(id, linearDeflection)"));
        assert!(bindings.contains("val::global(\"Uint8Array\").new_(typed_memory_view("));

        let kernel = emit_kernel(&[&EXPORT_BYTES]);
        assert!(kernel.contains(
            "std::string OcctKernel::exportStlBinary(uint32_t id, double linearDeflection)"
        ));
    }

    #[test]
    fn skip_methods_are_excluded() {
        static SKIPPED: MethodSpec = MethodSpec {
            name: "makeEllipsoid",
            kind: MethodKind::Skip,
            params: &[],
            return_type: ReturnType::ShapeId,
            occt_class: "",
            ctor_args: "",
            setup_code: "",
            includes: &[],
            category: "Primitives",
        };
        let methods: Vec<&MethodSpec> = vec![&SKIPPED, &MAKE_BOX];
        let kernel = emit_kernel(&methods);
        let bindings = emit_bindings(&methods);

        assert!(!kernel.contains("makeEllipsoid"));
        assert!(!bindings.contains("makeEllipsoid"));
    }

    #[test]
    fn includes_are_deduplicated_and_sorted() {
        let methods: Vec<&MethodSpec> = vec![&MAKE_BOX, &FUSE, &CHAMFER];
        let output = emit_kernel(&methods);

        // All includes should appear exactly once.
        let count = output.matches("#include <TopoDS.hxx>").count();
        assert_eq!(count, 1);

        // Sorted: BRepAlgoAPI_Fuse before BRepPrimAPI_MakeBox.
        let fuse_pos = output
            .find("#include <BRepAlgoAPI_Fuse.hxx>")
            .expect("fuse include");
        let box_pos = output
            .find("#include <BRepPrimAPI_MakeBox.hxx>")
            .expect("box include");
        assert!(fuse_pos < box_pos);
    }

    #[test]
    fn custom_body_bool_return() {
        static IS_VALID: MethodSpec = MethodSpec {
            name: "isValid",
            kind: MethodKind::CustomBody,
            params: &[FacadeParam::ShapeId("id")],
            return_type: ReturnType::Bool,
            occt_class: "",
            ctor_args: "",
            setup_code: "BRepCheck_Analyzer checker(get(id));\nreturn checker.IsValid();",
            includes: &["BRepCheck_Analyzer.hxx"],
            category: "healing",
        };
        let output = emit_kernel(&[&IS_VALID]);
        assert!(output.contains("bool OcctKernel::isValid(uint32_t id)"));
        assert!(output.contains("BRepCheck_Analyzer checker(get(id))"));
    }

    #[test]
    fn custom_body_void_return() {
        static BUILD_CURVES: MethodSpec = MethodSpec {
            name: "buildCurves3d",
            kind: MethodKind::CustomBody,
            params: &[FacadeParam::ShapeId("wireId")],
            return_type: ReturnType::Void,
            occt_class: "",
            ctor_args: "",
            setup_code: "BRepLib::BuildCurves3d(get(wireId));",
            includes: &["BRepLib.hxx"],
            category: "healing",
        };
        let output = emit_kernel(&[&BUILD_CURVES]);
        assert!(output.contains("void OcctKernel::buildCurves3d(uint32_t wireId)"));
        assert!(output.contains("BRepLib::BuildCurves3d(get(wireId))"));
    }
}
