//! Declarative method configuration for the facade code generator.
//!
//! Each entry in [`TARGET_METHODS`] describes one `OcctKernel` method that
//! can be auto-generated from a template. Methods with complex multi-step
//! logic are marked [`MethodKind::Skip`] and remain hand-written.

use anyhow::{Result, bail};

use super::types::{FacadeParam, MethodKind, MethodSpec, ReturnType};

/// All facade methods that the code generator knows about.
///
/// Methods marked [`MethodKind::Skip`] are listed for completeness but
/// will not produce generated code.
static TARGET_METHODS: &[MethodSpec] = &[
    // ── Primitives ──────────────────────────────────────────────────
    MethodSpec {
        name: "makeBox",
        kind: MethodKind::SimpleShape,
        params: &[
            FacadeParam::Double("dx"),
            FacadeParam::Double("dy"),
            FacadeParam::Double("dz"),
        ],
        occt_class: "BRepPrimAPI_MakeBox",
        ctor_args: "dx, dy, dz",
        setup_code: "",
        includes: &[],
        category: "primitives",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeBoxFromCorners",
        kind: MethodKind::SimpleShape,
        params: &[
            FacadeParam::Double("x1"),
            FacadeParam::Double("y1"),
            FacadeParam::Double("z1"),
            FacadeParam::Double("x2"),
            FacadeParam::Double("y2"),
            FacadeParam::Double("z2"),
        ],
        occt_class: "BRepPrimAPI_MakeBox",
        ctor_args: "gp_Pnt(x1, y1, z1), gp_Pnt(x2, y2, z2)",
        setup_code: "",
        includes: &["gp_Pnt.hxx"],
        category: "primitives",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeCylinder",
        kind: MethodKind::SimpleShape,
        params: &[FacadeParam::Double("radius"), FacadeParam::Double("height")],
        occt_class: "BRepPrimAPI_MakeCylinder",
        ctor_args: "radius, height",
        setup_code: "",
        includes: &[],
        category: "primitives",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeSphere",
        kind: MethodKind::SimpleShape,
        params: &[FacadeParam::Double("radius")],
        occt_class: "BRepPrimAPI_MakeSphere",
        ctor_args: "radius",
        setup_code: "",
        includes: &[],
        category: "primitives",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeCone",
        kind: MethodKind::SimpleShape,
        params: &[
            FacadeParam::Double("r1"),
            FacadeParam::Double("r2"),
            FacadeParam::Double("height"),
        ],
        occt_class: "BRepPrimAPI_MakeCone",
        ctor_args: "r1, r2, height",
        setup_code: "",
        includes: &[],
        category: "primitives",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeTorus",
        kind: MethodKind::SimpleShape,
        params: &[
            FacadeParam::Double("majorRadius"),
            FacadeParam::Double("minorRadius"),
        ],
        occt_class: "BRepPrimAPI_MakeTorus",
        ctor_args: "majorRadius, minorRadius",
        setup_code: "",
        includes: &[],
        category: "primitives",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeEllipsoid",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::Double("rx"),
            FacadeParam::Double("ry"),
            FacadeParam::Double("rz"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
double maxR = std::max({rx, ry, rz});
BRepPrimAPI_MakeSphere sphereMaker(maxR);
sphereMaker.Build();
if (!sphereMaker.IsDone()) {
    throw std::runtime_error(\"makeEllipsoid: sphere construction failed\");
}
gp_GTrsf gt;
gt.SetValue(1, 1, rx / maxR);
gt.SetValue(2, 2, ry / maxR);
gt.SetValue(3, 3, rz / maxR);
BRepBuilderAPI_GTransform xform(sphereMaker.Shape(), gt, true);
if (!xform.IsDone()) {
    throw std::runtime_error(\"makeEllipsoid: transform failed\");
}
return store(xform.Shape());",
        includes: &[
            "BRepPrimAPI_MakeSphere.hxx",
            "BRepBuilderAPI_GTransform.hxx",
            "gp_GTrsf.hxx",
        ],
        category: "primitives",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "halfSpace",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::Double("ox"),
            FacadeParam::Double("oy"),
            FacadeParam::Double("oz"),
            FacadeParam::Double("nx"),
            FacadeParam::Double("ny"),
            FacadeParam::Double("nz"),
        ],
        occt_class: "",
        ctor_args: "",
        // Infinite solid bounded by the plane (origin, normal). The reference
        // point sits on the +normal side, so the solid fills the half the
        // normal points into.
        setup_code: "\
gp_Pnt origin(ox, oy, oz);
gp_Dir normal(nx, ny, nz);
gp_Pln plane(origin, normal);
TopoDS_Face face = BRepBuilderAPI_MakeFace(plane).Face();
gp_Pnt refPnt = origin.Translated(gp_Vec(normal));
BRepPrimAPI_MakeHalfSpace maker(face, refPnt);
if (!maker.IsDone()) {
    throw std::runtime_error(\"halfSpace: construction failed\");
}
return store(maker.Solid());",
        includes: &[
            "BRepPrimAPI_MakeHalfSpace.hxx",
            "BRepBuilderAPI_MakeFace.hxx",
            "gp_Pln.hxx",
            "gp_Pnt.hxx",
            "gp_Dir.hxx",
            "gp_Vec.hxx",
        ],
        category: "primitives",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeRectangle",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::Double("width"), FacadeParam::Double("height")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
gp_Pnt p0(0, 0, 0), p1(width, 0, 0), p2(width, height, 0), p3(0, height, 0);
BRepBuilderAPI_MakeWire wireMaker;
wireMaker.Add(BRepBuilderAPI_MakeEdge(p0, p1).Edge());
wireMaker.Add(BRepBuilderAPI_MakeEdge(p1, p2).Edge());
wireMaker.Add(BRepBuilderAPI_MakeEdge(p2, p3).Edge());
wireMaker.Add(BRepBuilderAPI_MakeEdge(p3, p0).Edge());
if (!wireMaker.IsDone()) {
    throw std::runtime_error(\"makeRectangle: wire construction failed\");
}
BRepBuilderAPI_MakeFace faceMaker(wireMaker.Wire());
if (!faceMaker.IsDone()) {
    throw std::runtime_error(\"makeRectangle: face construction failed\");
}
return store(faceMaker.Shape());",
        includes: &[
            "BRepBuilderAPI_MakeEdge.hxx",
            "BRepBuilderAPI_MakeFace.hxx",
            "BRepBuilderAPI_MakeWire.hxx",
            "gp_Pnt.hxx",
        ],
        category: "primitives",
        return_type: ReturnType::ShapeId,
    },
    // ── Booleans ────────────────────────────────────────────────────
    MethodSpec {
        name: "fuse",
        kind: MethodKind::BooleanOp,
        params: &[FacadeParam::ShapeId("a"), FacadeParam::ShapeId("b")],
        occt_class: "BRepAlgoAPI_Fuse",
        ctor_args: "get(a), get(b)",
        setup_code: "",
        includes: &[],
        category: "booleans",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "cut",
        kind: MethodKind::BooleanOp,
        params: &[FacadeParam::ShapeId("a"), FacadeParam::ShapeId("b")],
        occt_class: "BRepAlgoAPI_Cut",
        ctor_args: "get(a), get(b)",
        setup_code: "",
        includes: &[],
        category: "booleans",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "common",
        kind: MethodKind::BooleanOp,
        params: &[FacadeParam::ShapeId("a"), FacadeParam::ShapeId("b")],
        occt_class: "BRepAlgoAPI_Common",
        ctor_args: "get(a), get(b)",
        setup_code: "",
        includes: &[],
        category: "booleans",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "section",
        kind: MethodKind::BooleanOp,
        params: &[FacadeParam::ShapeId("a"), FacadeParam::ShapeId("b")],
        occt_class: "BRepAlgoAPI_Section",
        ctor_args: "get(a), get(b)",
        setup_code: "",
        includes: &[],
        category: "booleans",
        return_type: ReturnType::ShapeId,
    },
    // The plane overload of BRepAlgoAPI_Section. `section` takes a shape as the
    // tool, so sectioning by a plane means building a face large enough to span
    // the target -- the caller has to size it from a bounding box, and a face
    // that is too small silently returns a partial section. gp_Pln is infinite,
    // so there is nothing to size.
    //
    // Approximation stays at its default (off), so the section keeps its
    // analytic geometry: the section of a cylinder comes back as a circle edge
    // whose radius is exact, not as a polyline or a BSpline fit.
    MethodSpec {
        name: "sectionPlane",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("shapeId"),
            FacadeParam::Double("ox"),
            FacadeParam::Double("oy"),
            FacadeParam::Double("oz"),
            FacadeParam::Double("nx"),
            FacadeParam::Double("ny"),
            FacadeParam::Double("nz"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
gp_Pln plane(gp_Pnt(ox, oy, oz), gp_Dir(nx, ny, nz));
// PerformNow = false: build explicitly so a failure is reported here rather
// than from the constructor.
OnCopies<BRepAlgoAPI_Section> op(get(shapeId), plane, Standard_False);
op.Build();
if (!op.IsDone() || op.HasErrors()) {
    throw std::runtime_error(\"sectionPlane: section failed\");
}
return store(op.Shape());",
        includes: &[
            "BRepAlgoAPI_Section.hxx",
            "gp_Pln.hxx",
            "gp_Pnt.hxx",
            "gp_Dir.hxx",
        ],
        category: "booleans",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "intersect",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("a"), FacadeParam::ShapeId("b")],
        occt_class: "",
        ctor_args: "",
        setup_code: "return common(a, b);",
        includes: &[],
        category: "booleans",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        // BRepAlgoAPI_BuilderAlgo is the General Fuse: it splits the inputs at
        // every intersection and keeps every cell, so overlapping solids come
        // back as a multi-shell compound whose volume is the plain sum. Only
        // BRepAlgoAPI_Fuse with the rest of the inputs as tools is a union.
        name: "fuseAll",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::VectorShapeIds("shapeIds")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (shapeIds.empty()) {
    throw std::runtime_error(\"fuseAll: no shapes provided\");
}
if (shapeIds.size() == 1) {
    return store(get(shapeIds[0]));
}
NCollection_List<TopoDS_Shape> args;
args.Append(get(shapeIds[0]));
NCollection_List<TopoDS_Shape> tools;
for (size_t i = 1; i < shapeIds.size(); ++i) {
    tools.Append(get(shapeIds[i]));
}
OnCopies<BRepAlgoAPI_Fuse> fuser;
fuser.SetArguments(args);
fuser.SetTools(tools);
fuser.SetRunParallel(true);
fuser.SetUseOBB(allFinite(args) && allFinite(tools));
fuser.Build();
if (!fuser.IsDone() || fuser.HasErrors()) {
    throw std::runtime_error(\"fuseAll: operation failed\");
}
return store(fuser.Shape());",
        includes: &["BRepAlgoAPI_Fuse.hxx", "NCollection_List.hxx", "TopoDS_Shape.hxx"],
        category: "booleans",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "intersectionCells",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::VectorShapeIds("shapeIds")],
        occt_class: "",
        ctor_args: "",
        // Union of all regions covered by two or more of the inputs, via
        // BOPAlgo_CellsBuilder cell selection (each pairwise overlap is added
        // with the same material, then internal boundaries are removed).
        setup_code: "\
if (shapeIds.size() < 2) {
    throw std::runtime_error(\"intersectionCells: need at least 2 shapes\");
}
std::vector<TopoDS_Shape> shapes;
NCollection_List<TopoDS_Shape> args;
for (uint32_t sid : shapeIds) {
    const auto& s = get(sid);
    shapes.push_back(s);
    args.Append(s);
}
BOPAlgo_CellsBuilder builder;
builder.SetArguments(args);
builder.SetNonDestructive(true);
builder.Perform();
if (builder.HasErrors()) {
    throw std::runtime_error(\"intersectionCells: build failed\");
}
builder.RemoveAllFromResult();
for (size_t i = 0; i < shapes.size(); ++i) {
    for (size_t j = i + 1; j < shapes.size(); ++j) {
        NCollection_List<TopoDS_Shape> take;
        take.Append(shapes[i]);
        take.Append(shapes[j]);
        NCollection_List<TopoDS_Shape> avoid;
        builder.AddToResult(take, avoid, 1, false);
    }
}
builder.RemoveInternalBoundaries();
return store(builder.Shape());",
        includes: &[
            "BOPAlgo_CellsBuilder.hxx",
            "NCollection_List.hxx",
            "TopoDS_Shape.hxx",
        ],
        category: "booleans",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "cutAll",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("shapeId"), FacadeParam::VectorShapeIds("toolIds")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (toolIds.empty()) {
    return store(get(shapeId));
}
NCollection_List<TopoDS_Shape> args;
args.Append(get(shapeId));
NCollection_List<TopoDS_Shape> tools;
for (uint32_t tid : toolIds) {
    tools.Append(get(tid));
}
OnCopies<BRepAlgoAPI_Cut> cutter;
cutter.SetArguments(args);
cutter.SetTools(tools);
cutter.SetRunParallel(true);
cutter.SetUseOBB(allFinite(args) && allFinite(tools));
cutter.Build();
if (!cutter.IsDone() || cutter.HasErrors()) {
    throw std::runtime_error(\"cutAll: operation failed\");
}
return store(cutter.Shape());",
        includes: &["BRepAlgoAPI_Cut.hxx", "NCollection_List.hxx", "TopoDS_Shape.hxx"],
        category: "booleans",
        return_type: ReturnType::ShapeId,
    },
    // One entry point for the boolean family with every knob exposed: fuse,
    // cut or common of any number of arguments against any number of tools,
    // glue (0 off, 1 shift, 2 full), a fuzzy value (0 off), result
    // simplification (an angular tolerance; 0 off), and history when
    // hashUpperBound is positive: the faces whose hashes are passed, plus every
    // input edge (0: none collected, so plain booleans pay nothing).
    MethodSpec {
        name: "booleanOp",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::Int("opCode"),
            FacadeParam::VectorShapeIds("argIds"),
            FacadeParam::VectorShapeIds("toolIds"),
            FacadeParam::Int("glue"),
            FacadeParam::Double("fuzzyValue"),
            FacadeParam::Double("simplifyAngularTolerance"),
            FacadeParam::VectorInt("inputFaceHashes"),
            FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (argIds.empty() || toolIds.empty()) {
    throw std::runtime_error(\"booleanOp: needs at least one argument and one tool\");
}
if (!inputFaceHashes.empty() && hashUpperBound <= 0) {
    throw std::runtime_error(\"booleanOp: hashUpperBound must be positive with face hashes\");
}
std::unique_ptr<BRepAlgoAPI_BooleanOperation> op;
switch (opCode) {
case 0: op = std::make_unique<OnCopies<BRepAlgoAPI_Fuse>>(); break;
case 1: op = std::make_unique<OnCopies<BRepAlgoAPI_Cut>>(); break;
case 2: op = std::make_unique<OnCopies<BRepAlgoAPI_Common>>(); break;
default: throw std::runtime_error(\"booleanOp: opCode must be 0 (fuse), 1 (cut) or 2 (common)\");
}
NCollection_List<TopoDS_Shape> args;
for (uint32_t id : argIds) args.Append(get(id));
NCollection_List<TopoDS_Shape> tools;
for (uint32_t id : toolIds) tools.Append(get(id));
op->SetArguments(args);
op->SetTools(tools);
switch (glue) {
case 0: break;
case 1: op->SetGlue(BOPAlgo_GlueShift); break;
case 2: op->SetGlue(BOPAlgo_GlueFull); break;
default: throw std::runtime_error(\"booleanOp: glue must be 0 (off), 1 (shift) or 2 (full)\");
}
if (fuzzyValue > 0.0) op->SetFuzzyValue(fuzzyValue);
op->SetRunParallel(true);
op->SetUseOBB(allFinite(args) && allFinite(tools));
op->Build();
if (opCode == 0) {
    std::vector<TopoDS_Shape> operands;
    for (const TopoDS_Shape& s : args) operands.push_back(s);
    for (const TopoDS_Shape& s : tools) operands.push_back(s);
    recoverLostFuse(*op, operands);
}
if (!op->IsDone() || op->HasErrors()) {
    throw std::runtime_error(\"booleanOp: operation failed\");
}
TopoDS_Shape result = op->Shape();
if (simplifyAngularTolerance > 0.0) {
    // SimplifyResult would merge in place, into faces the operands still hold.
    UnifyOptions options;
    options.linearTolerance = op->FuzzyValue();
    options.angularTolerance = simplifyAngularTolerance;
    options.concatBSplines = true;
    Handle(BRepTools_History) simplified;
    result = unifyCopy(result, options, &simplified);
    op->History()->Merge(simplified);
}
EvolutionData evo;
evo.resultId = store(result);
if (hashUpperBound > 0) {
    std::unordered_set<int> tracked(inputFaceHashes.begin(), inputFaceHashes.end());
    TopologyIndex positions(result);
    for (const TopoDS_Shape& s : args) appendEvolution(evo, *op, s, positions, tracked, hashUpperBound);
    for (const TopoDS_Shape& s : tools) appendEvolution(evo, *op, s, positions, tracked, hashUpperBound);
}
return evo;",
        includes: &[
            "BRepAlgoAPI_Fuse.hxx", "BRepAlgoAPI_Cut.hxx", "BRepAlgoAPI_Common.hxx",
            "BRepAlgoAPI_BooleanOperation.hxx", "BOPAlgo_GlueEnum.hxx", "BRepTools_History.hxx",
            "NCollection_List.hxx", "TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx", "memory",
            "unordered_set",
        ],
        category: "booleans",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "booleanPipeline",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("baseId"),
            FacadeParam::VectorInt("opCodes"),
            FacadeParam::VectorShapeIds("toolIds"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (opCodes.size() != toolIds.size()) {
    throw std::runtime_error(\"booleanPipeline: opCodes and toolIds must have same length\");
}
TopoDS_Shape current = get(baseId);
for (size_t i = 0; i < opCodes.size(); i++) {
    const auto& tool = get(toolIds[i]);
    bool isLast = (i == opCodes.size() - 1);
    switch (opCodes[i]) {
    case 0: { OnCopies<BRepAlgoAPI_Fuse> op; buildBoolean(op, current, tool); if (!op.IsDone() || op.HasErrors()) throw std::runtime_error(\"booleanPipeline: fuse step failed\"); current = op.Shape(); break; }
    case 1: { OnCopies<BRepAlgoAPI_Cut> op; buildBoolean(op, current, tool); if (!op.IsDone() || op.HasErrors()) throw std::runtime_error(\"booleanPipeline: cut step failed\"); current = op.Shape(); break; }
    case 2: { OnCopies<BRepAlgoAPI_Common> op; buildBoolean(op, current, tool); if (!op.IsDone() || op.HasErrors()) throw std::runtime_error(\"booleanPipeline: intersect step failed\"); current = op.Shape(); break; }
    default: throw std::runtime_error(\"booleanPipeline: unknown opCode\");
    }
    if (isLast) {
        current = unifyCopy(current, {}, nullptr);
    }
}
return store(current);",
        includes: &[
            "BRepAlgoAPI_Fuse.hxx", "BRepAlgoAPI_Cut.hxx", "BRepAlgoAPI_Common.hxx",
        ],
        category: "booleans",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "split",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("shapeId"), FacadeParam::VectorShapeIds("toolIds")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
NCollection_List<TopoDS_Shape> args;
args.Append(get(shapeId));
NCollection_List<TopoDS_Shape> tools;
for (uint32_t tid : toolIds) {
    tools.Append(get(tid));
}
BRepAlgoAPI_Splitter splitter;
splitter.SetArguments(args);
splitter.SetTools(tools);
splitter.Build();
if (!splitter.IsDone() || splitter.HasErrors()) {
    throw std::runtime_error(\"split: operation failed\");
}
return store(splitter.Shape());",
        includes: &["BRepAlgoAPI_Splitter.hxx", "NCollection_List.hxx", "TopoDS_Shape.hxx"],
        category: "booleans",
        return_type: ReturnType::ShapeId,
    },
    // The core option setters of BRepAlgoAPI_Splitter (and its
    // BRepAlgoAPI_BuilderAlgo / BOPAlgo_Options bases) that the wrapper can
    // actually honour. Kept alongside split so the existing raw entry point
    // keeps its arity; the TS wrapper dispatches between the two from its
    // options argument. Post-build simplification is composed by callers from
    // unifySameDomainWithin; parallel/OBB switches and history flags do not
    // belong here because this build is single-threaded, OBB changes results
    // on unbounded shapes, and split returns no history.
    MethodSpec {
        name: "splitWithOptions",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("shapeId"),
            FacadeParam::VectorShapeIds("toolIds"),
            FacadeParam::Double("fuzzyValue"),
            FacadeParam::Int("glue"),
            FacadeParam::Bool("nonDestructive"),
            FacadeParam::Bool("checkInverted"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
NCollection_List<TopoDS_Shape> args;
args.Append(get(shapeId));
NCollection_List<TopoDS_Shape> tools;
for (uint32_t tid : toolIds) {
    tools.Append(get(tid));
}
BRepAlgoAPI_Splitter splitter;
splitter.SetArguments(args);
splitter.SetTools(tools);
if (fuzzyValue > 0.0) splitter.SetFuzzyValue(fuzzyValue);
switch (glue) {
case 0: break;
case 1: splitter.SetGlue(BOPAlgo_GlueShift); break;
case 2: splitter.SetGlue(BOPAlgo_GlueFull); break;
default: throw std::runtime_error(\"splitWithOptions: glue must be 0 (off), 1 (shift) or 2 (full)\");
}
splitter.SetNonDestructive(nonDestructive);
splitter.SetCheckInverted(checkInverted);
splitter.Build();
if (!splitter.IsDone() || splitter.HasErrors()) {
    throw std::runtime_error(\"splitWithOptions: operation failed\");
}
return store(splitter.Shape());",
        includes: &[
            "BRepAlgoAPI_Splitter.hxx", "BOPAlgo_GlueEnum.hxx",
            "NCollection_List.hxx", "TopoDS_Shape.hxx",
        ],
        category: "booleans",
        return_type: ReturnType::ShapeId,
    },
    // ── Modeling ────────────────────────────────────────────────────
    MethodSpec {
        name: "extrude",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("shapeId"),
            FacadeParam::Double("dx"),
            FacadeParam::Double("dy"),
            FacadeParam::Double("dz"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepPrimAPI_MakePrism maker(get(shapeId), gp_Vec(dx, dy, dz));
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(\"extrude: construction failed\");
}
return store(normalizeSolidOrientation(maker.Shape()));",
        includes: &["BRepPrimAPI_MakePrism.hxx", "gp_Vec.hxx"],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "revolve",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("shapeId"),
            FacadeParam::Double("px"),
            FacadeParam::Double("py"),
            FacadeParam::Double("pz"),
            FacadeParam::Double("dx"),
            FacadeParam::Double("dy"),
            FacadeParam::Double("dz"),
            FacadeParam::Double("angleRad"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepPrimAPI_MakeRevol maker(get(shapeId), gp_Ax1(gp_Pnt(px, py, pz), gp_Dir(dx, dy, dz)), angleRad);
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(\"revolve: construction failed\");
}
// A profile face whose normal opposes the axis of revolution yields the same
// inside-out solid as extrude; normalize so downstream booleans accept it.
return store(normalizeSolidOrientation(maker.Shape()));",
        includes: &["BRepPrimAPI_MakeRevol.hxx", "gp_Ax1.hxx", "gp_Dir.hxx", "gp_Pnt.hxx"],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "fillet",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("solidId"),
            FacadeParam::VectorShapeIds("edgeIds"),
            FacadeParam::Double("radius"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
std::vector<TopoDS_Edge> edges;
edges.reserve(edgeIds.size());
for (uint32_t eid : edgeIds) {
    edges.push_back(TopoDS::Edge(get(eid)));
}
return store(buildFillet(TopoDS::Solid(get(solidId)), edgeIds, edges, {radius}, {}, \"fillet\", true).shape);",
        includes: &["BRepFilletAPI_MakeFillet.hxx", "TopoDS.hxx"],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "chamfer",
        kind: MethodKind::FilletLike,
        params: &[
            FacadeParam::ShapeId("solidId"),
            FacadeParam::VectorShapeIds("edgeIds"),
            FacadeParam::Double("distance"),
        ],
        occt_class: "BRepFilletAPI_MakeChamfer",
        ctor_args: "TopoDS::Solid(get(solidId))",
        setup_code: "",
        includes: &["TopoDS.hxx"],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "chamferDistAngle",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("solidId"), FacadeParam::VectorShapeIds("edgeIds"),
            FacadeParam::Double("distance"), FacadeParam::Double("angleDeg"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
double angleRad = angleDeg * M_PI / 180.0;
const auto& solid = get(solidId);
BRepFilletAPI_MakeChamfer maker(TopoDS::Solid(solid));
for (uint32_t eid : edgeIds) {
    const TopoDS_Edge& edge = TopoDS::Edge(get(eid));
    TopoDS_Face adjFace;
    for (TopExp_Explorer ex(solid, TopAbs_FACE); ex.More(); ex.Next()) {
        const TopoDS_Face& f = TopoDS::Face(ex.Current());
        for (TopExp_Explorer ex2(f, TopAbs_EDGE); ex2.More(); ex2.Next()) {
            if (ex2.Current().IsSame(edge)) { adjFace = f; break; }
        }
        if (!adjFace.IsNull()) break;
    }
    if (adjFace.IsNull()) {
        throw std::runtime_error(\"chamferDistAngle: no adjacent face found for edge\");
    }
    maker.AddDA(distance, angleRad, edge, adjFace);
}
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(\"chamferDistAngle: operation failed\");
}
return store(validateFilletResult(unwrapSingletonSolid(maker.Shape()), get(solidId), \"chamferDistAngle\", true));",
        includes: &["BRepFilletAPI_MakeChamfer.hxx", "TopExp_Explorer.hxx", "TopoDS.hxx"],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    // Asymmetric (two-distance) chamfer: distance1 measured on the reference
    // face, distance2 on the edge's other adjacent face. referenceFaceId == 0
    // selects the first adjacent face (the same default chamferDistAngle uses).
    MethodSpec {
        name: "chamferAsymmetric",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("solidId"), FacadeParam::ShapeId("edgeId"),
            FacadeParam::Double("distance1"), FacadeParam::Double("distance2"),
            FacadeParam::Uint32("referenceFaceId"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& solid = get(solidId);
const TopoDS_Edge& edge = TopoDS::Edge(get(edgeId));
BRepFilletAPI_MakeChamfer maker(TopoDS::Solid(solid));
TopoDS_Face refFace;
if (referenceFaceId != 0) {
    refFace = TopoDS::Face(get(referenceFaceId));
    bool adjacent = false;
    for (TopExp_Explorer ex(refFace, TopAbs_EDGE); ex.More(); ex.Next()) {
        if (ex.Current().IsSame(edge)) { adjacent = true; break; }
    }
    if (!adjacent) {
        throw std::runtime_error(\"chamferAsymmetric: referenceFace is not adjacent to the edge\");
    }
} else {
    for (TopExp_Explorer ex(solid, TopAbs_FACE); ex.More(); ex.Next()) {
        const TopoDS_Face& f = TopoDS::Face(ex.Current());
        for (TopExp_Explorer ex2(f, TopAbs_EDGE); ex2.More(); ex2.Next()) {
            if (ex2.Current().IsSame(edge)) { refFace = f; break; }
        }
        if (!refFace.IsNull()) break;
    }
    if (refFace.IsNull()) {
        throw std::runtime_error(\"chamferAsymmetric: no adjacent face found for edge\");
    }
}
maker.Add(distance1, distance2, edge, refFace);
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(\"chamferAsymmetric: operation failed\");
}
return store(validateFilletResult(unwrapSingletonSolid(maker.Shape()), get(solidId), \"chamferAsymmetric\", true));",
        includes: &["BRepFilletAPI_MakeChamfer.hxx", "TopExp_Explorer.hxx", "TopoDS.hxx"],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    // Per-edge radii in one BRepFilletAPI_MakeFillet: edge i gets a constant radius
    // when startRadii[i] == endRadii[i], else a radius running linearly from
    // startRadii[i] at its first vertex to endRadii[i] at its last (FreeCAD
    // Part::Fillet's model). Tangent-continuous edges share one radius law, so
    // radii must agree where two given edges meet, and a 0 is only accepted at
    // an open end of a contour; see addFilletRadii.
    MethodSpec {
        name: "filletRadii",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("solidId"),
            FacadeParam::VectorShapeIds("edgeIds"),
            FacadeParam::VectorDouble("startRadii"),
            FacadeParam::VectorDouble("endRadii"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (edgeIds.empty()) {
    throw std::runtime_error(\"filletRadii: no edges given\");
}
if (startRadii.size() != edgeIds.size() || endRadii.size() != edgeIds.size()) {
    throw std::runtime_error(\"filletRadii: startRadii and endRadii need one entry per edge\");
}
std::vector<TopoDS_Edge> edges;
edges.reserve(edgeIds.size());
for (uint32_t eid : edgeIds) {
    edges.push_back(TopoDS::Edge(get(eid)));
}
return store(buildFillet(get(solidId), edgeIds, edges, startRadii, endRadii, \"filletRadii\", true).shape);",
        includes: &["BRepFilletAPI_MakeFillet.hxx", "TopoDS.hxx"],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    // Per-edge two-distance chamfer in one BRepFilletAPI_MakeChamfer: distances1[i]
    // is set back on edge i's reference face, distances2[i] on its other face; equal
    // distances give the symmetric chamfer `chamfer` builds. referenceFaceIds is
    // empty (every edge uses its first adjacent face, chamferAsymmetric's default)
    // or has one entry per edge, where 0 also selects that default. OCCT gives a
    // contour of tangent-continuous edges one chamfer, so edges of one contour
    // must ask for the same setbacks, matched face to face (checkChamferContours).
    MethodSpec {
        name: "chamferDistances",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("solidId"),
            FacadeParam::VectorShapeIds("edgeIds"),
            FacadeParam::VectorDouble("distances1"),
            FacadeParam::VectorDouble("distances2"),
            FacadeParam::VectorShapeIds("referenceFaceIds"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& solid = get(solidId);
const std::vector<ChamferEdge> specs =
    chamferEdges(solid, edgeIds, referenceFaceIds, distances1, distances2, false,
                 \"chamferDistances\", [this](uint32_t id) -> const TopoDS_Shape& { return get(id); });
BRepFilletAPI_MakeChamfer maker(solid);
for (const ChamferEdge& edge : specs) {
    addChamferEdge(maker, edge);
}
checkChamferContours(solid, maker, edgeIds, specs, \"chamferDistances\");
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(chamferEdgesFailure(solid, edgeIds, specs, \"chamferDistances\"));
}
return store(validateFilletResult(unwrapSingletonSolid(maker.Shape()), get(solidId), \"chamferDistances\", true));",
        includes: &["BRepFilletAPI_MakeChamfer.hxx", "TopoDS.hxx"],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    // Per-edge distance-angle chamfer: distances[i] on edge i's reference face and
    // anglesDeg[i] (degrees, as chamferDistAngle takes) from that face.
    // referenceFaceIds works as in chamferDistances. Edges of one contour measured
    // from opposite faces must make the same setbacks wherever the faces meet
    // (checkOppositeDistAngles).
    MethodSpec {
        name: "chamferDistAngles",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("solidId"),
            FacadeParam::VectorShapeIds("edgeIds"),
            FacadeParam::VectorDouble("distances"),
            FacadeParam::VectorDouble("anglesDeg"),
            FacadeParam::VectorShapeIds("referenceFaceIds"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
std::vector<double> anglesRad(anglesDeg.size());
for (size_t i = 0; i < anglesDeg.size(); ++i) {
    anglesRad[i] = anglesDeg[i] * M_PI / 180.0;
}
const auto& solid = get(solidId);
const std::vector<ChamferEdge> specs =
    chamferEdges(solid, edgeIds, referenceFaceIds, distances, anglesRad, true,
                 \"chamferDistAngles\", [this](uint32_t id) -> const TopoDS_Shape& { return get(id); });
BRepFilletAPI_MakeChamfer maker(solid);
for (const ChamferEdge& edge : specs) {
    addChamferEdge(maker, edge);
}
checkChamferContours(solid, maker, edgeIds, specs, \"chamferDistAngles\");
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(chamferEdgesFailure(solid, edgeIds, specs, \"chamferDistAngles\"));
}
return store(validateFilletResult(unwrapSingletonSolid(maker.Shape()), get(solidId), \"chamferDistAngles\", true));",
        includes: &["BRepFilletAPI_MakeChamfer.hxx", "TopoDS.hxx"],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "shell",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("solidId"), FacadeParam::VectorShapeIds("faceIds"),
            FacadeParam::Double("thickness"), FacadeParam::Double("tolerance"),
        ],
        occt_class: "",
        ctor_args: "",
        // OCCT's MakeThickSolidByJoin offset sign selects which side of the
        // original surface the walls grow on: positive thickens outward
        // (bounding box grows by `thickness` on every open direction),
        // negative hollows inward (bounding box preserved). We negate so
        // `shell(solid, faces, thickness)` reads as "hollow `solid` inward by
        // `thickness`" — the conventional CAD interpretation, matching the
        // OCCT tutorial's `MakeThickSolidByJoin(body, faces, -thickness/50, ...)`.
        setup_code: "\
NCollection_List<TopoDS_Shape> facesToRemove;
for (uint32_t fid : faceIds) {
    facesToRemove.Append(get(fid));
}
return store(normalizeSolidOrientation(thickSolid(soleMember(get(solidId)), facesToRemove, thickness,
                                                  tolerance, GeomAbs_Arc, \"shell\")));",
        includes: &["BRepOffsetAPI_MakeThickSolid.hxx", "NCollection_List.hxx"],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "offset",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("solidId"),
            FacadeParam::Double("distance"),
            FacadeParam::Double("tolerance"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepOffsetAPI_MakeOffsetShape maker;
maker.PerformByJoin(soleMember(get(solidId)), distance, tolerance);
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(\"offset: operation failed\");
}
return store(requireInwardResult(requireShape(maker.Shape(), \"offset\"), soleMember(get(solidId)), -distance, \"offset\"));",
        includes: &["BRepOffsetAPI_MakeOffsetShape.hxx"],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    // `shell` / `offset` with a caller-chosen join type. The plain variants
    // leave OCCT's default `GeomAbs_Arc`, which rounds every edge where the
    // offset faces move apart (radius = thickness). `GeomAbs_Intersection`
    // extends those faces until they meet instead, keeping the edge sharp -
    // FreeCAD's "Join type: Intersection". `joinType` is a raw code decoded
    // by the emitted `solidJoinType` helper; the TS wrapper translates the
    // `JoinType` enum, whose values differ.
    MethodSpec {
        name: "shellWithJoin",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("solidId"), FacadeParam::VectorShapeIds("faceIds"),
            FacadeParam::Double("thickness"), FacadeParam::Double("tolerance"),
            FacadeParam::Int("joinType"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const GeomAbs_JoinType jt = solidJoinType(joinType, \"shellWithJoin\");
NCollection_List<TopoDS_Shape> facesToRemove;
for (uint32_t fid : faceIds) {
    facesToRemove.Append(get(fid));
}
return store(normalizeSolidOrientation(thickSolid(soleMember(get(solidId)), facesToRemove, thickness,
                                                  tolerance, jt, \"shellWithJoin\")));",
        includes: &[
            "BRepOffsetAPI_MakeThickSolid.hxx", "NCollection_List.hxx", "GeomAbs_JoinType.hxx",
            "BRepOffset_Mode.hxx",
        ],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "offsetWithJoin",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("solidId"),
            FacadeParam::Double("distance"),
            FacadeParam::Double("tolerance"),
            FacadeParam::Int("joinType"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const GeomAbs_JoinType jt = solidJoinType(joinType, \"offsetWithJoin\");
BRepOffsetAPI_MakeOffsetShape maker;
maker.PerformByJoin(soleMember(get(solidId)), distance, tolerance, BRepOffset_Skin, Standard_False,
                    Standard_False, jt);
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(\"offsetWithJoin: operation failed\");
}
return store(requireInwardResult(requireShape(maker.Shape(), \"offsetWithJoin\"), soleMember(get(solidId)), -distance, \"offsetWithJoin\"));",
        includes: &[
            "BRepOffsetAPI_MakeOffsetShape.hxx", "GeomAbs_JoinType.hxx", "BRepOffset_Mode.hxx",
        ],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    // Moves selected faces of a solid; `FaceOffset` in facade/src/kernel.cpp does the work.
    // `distances` has one entry per face, and `others` is the distance of every other face.
    MethodSpec {
        name: "offsetFaces",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("solidId"), FacadeParam::VectorShapeIds("faceIds"),
            FacadeParam::VectorDouble("distances"), FacadeParam::Double("others"),
            FacadeParam::Double("tolerance"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
std::vector<TopoDS_Shape> faces;
faces.reserve(faceIds.size());
for (uint32_t fid : faceIds) {
    faces.push_back(get(fid));
}
FaceOffset maker(soleMember(get(solidId)), faceIds, faces, distances, others, tolerance,
                 \"offsetFaces\");
return store(maker.Shape());",
        includes: &[],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    // Stretches a shape at a plane; `Stretch` in facade/src/kernel.cpp does the work.
    MethodSpec {
        name: "stretch",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("shapeId"),
            FacadeParam::Double("ox"), FacadeParam::Double("oy"), FacadeParam::Double("oz"),
            FacadeParam::Double("nx"), FacadeParam::Double("ny"), FacadeParam::Double("nz"),
            FacadeParam::Double("distance"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
Stretch maker(get(shapeId), gp_Pnt(ox, oy, oz), gp_Vec(nx, ny, nz), distance, \"stretch\");
return store(maker.Shape());",
        includes: &[],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    // Moves a planar face of a shape along its normal, at the nearest prism section behind it.
    MethodSpec {
        name: "stretchFace",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("shapeId"), FacadeParam::ShapeId("faceId"),
            FacadeParam::Double("distance"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
Stretch maker(get(shapeId), get(faceId), faceId, distance, \"stretchFace\");
return store(maker.Shape());",
        includes: &[],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "draft",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("shapeId"), FacadeParam::ShapeId("faceId"),
            FacadeParam::Double("angleRad"),
            FacadeParam::Double("dx"), FacadeParam::Double("dy"), FacadeParam::Double("dz"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
gp_Dir pullDir(dx, dy, dz);
BRepOffsetAPI_DraftAngle maker(get(shapeId));
addDraftFace(maker, get(shapeId), get(faceId), faceId, pullDir, angleRad, gp_Pln(), \"draft\");
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(\"draft: operation failed\");
}
return store(maker.Shape());",
        includes: &["BRepOffsetAPI_DraftAngle.hxx", "gp_Dir.hxx", "gp_Pln.hxx"],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    // Draft several faces in one BRepOffsetAPI_DraftAngle: face i tilts by
    // anglesRad[i] about its intersection with the neutral plane through
    // (px, py, pz) with normal (nx, ny, nz); (dx, dy, dz) is the pull direction.
    // A positive angle removes material on the pull side, as in OCCT.
    MethodSpec {
        name: "draftFaces",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("shapeId"),
            FacadeParam::VectorShapeIds("faceIds"),
            FacadeParam::VectorDouble("anglesRad"),
            FacadeParam::Double("dx"),
            FacadeParam::Double("dy"),
            FacadeParam::Double("dz"),
            FacadeParam::Double("px"),
            FacadeParam::Double("py"),
            FacadeParam::Double("pz"),
            FacadeParam::Double("nx"),
            FacadeParam::Double("ny"),
            FacadeParam::Double("nz"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (faceIds.empty()) {
    throw std::runtime_error(\"draftFaces: no faces given\");
}
if (anglesRad.size() != faceIds.size()) {
    throw std::runtime_error(\"draftFaces: anglesRad needs one entry per face\");
}
// gp_Dir's own zero-length check is compiled out of OCCT release builds.
if (gp_Vec(dx, dy, dz).Magnitude() <= gp::Resolution()) {
    throw std::runtime_error(\"draftFaces: the pull direction is zero\");
}
if (gp_Vec(nx, ny, nz).Magnitude() <= gp::Resolution()) {
    throw std::runtime_error(\"draftFaces: the neutral plane normal is zero\");
}
const auto& shape = get(shapeId);
NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher> shapeFaces;
TopExp::MapShapes(shape, TopAbs_FACE, shapeFaces);
const gp_Dir pull(dx, dy, dz);
const gp_Pln neutralPlane(gp_Pnt(px, py, pz), gp_Dir(nx, ny, nz));
BRepOffsetAPI_DraftAngle maker(shape);
for (size_t i = 0; i < faceIds.size(); ++i) {
    const TopoDS_Shape& face = get(faceIds[i]);
    // DraftAngle silently skips a face that is not on the shape, such as one
    // taken from the shape before an earlier draft.
    if (!shapeFaces.Contains(face)) {
        throw std::runtime_error(\"draftFaces: face \" + std::to_string(faceIds[i]) +
                                 \" is not on the shape\");
    }
    if (!std::isfinite(anglesRad[i]) || std::abs(anglesRad[i]) >= M_PI / 2) {
        throw std::runtime_error(\"draftFaces: draft angles must lie strictly between -90 and 90 degrees\");
    }
    addDraftFace(maker, shape, face, faceIds[i], pull, anglesRad[i], neutralPlane, \"draftFaces\");
}
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(\"draftFaces: operation failed\");
}
return store(maker.Shape());",
        includes: &["BRepOffsetAPI_DraftAngle.hxx", "NCollection_IndexedMap.hxx", "TopExp.hxx", "TopTools_ShapeMapHasher.hxx", "TopoDS.hxx", "gp.hxx", "gp_Dir.hxx", "gp_Pln.hxx", "gp_Pnt.hxx", "gp_Vec.hxx"],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "thicken",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("shapeId"), FacadeParam::Double("thickness"),
            FacadeParam::Double("tolerance"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const TopoDS_Shape shape = soleMember(get(shapeId));
if (shape.ShapeType() == TopAbs_FACE || shape.ShapeType() == TopAbs_SHELL) {
    BRepOffset_MakeOffset offsetMaker;
    offsetMaker.Initialize(shape, thickness, tolerance, BRepOffset_Skin, false, false, GeomAbs_Arc, true);
    offsetMaker.MakeOffsetShape();
    if (!offsetMaker.IsDone()) {
        throw std::runtime_error(\"thicken: offset operation failed\");
    }
    return store(requireShape(offsetMaker.Shape(), \"thicken\"));
}
NCollection_List<TopoDS_Shape> emptyList;
BRepOffsetAPI_MakeThickSolid maker;
maker.MakeThickSolidByJoin(shape, emptyList, thickness, tolerance);
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(\"thicken: operation failed\");
}
// Built outward from a solid, the result is inside out.
return store(normalizeSolidOrientation(
    requireInwardResult(requireShape(maker.Shape(), \"thicken\"), shape, -thickness, \"thicken\")));",
        includes: &[
            "BRepOffset_MakeOffset.hxx", "BRepOffset_Mode.hxx",
            "BRepOffsetAPI_MakeThickSolid.hxx", "NCollection_List.hxx",
            "GeomAbs_JoinType.hxx",
        ],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "defeature",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("shapeId"), FacadeParam::VectorShapeIds("faceIds"),
            FacadeParam::Double("tolerance"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
NCollection_List<TopoDS_Shape> facesToRemove;
for (uint32_t fid : faceIds) {
    facesToRemove.Append(get(fid));
}
BRepAlgoAPI_Defeaturing maker;
maker.SetShape(get(shapeId));
maker.AddFacesToRemove(facesToRemove);
if (tolerance > 0.0) {
    maker.SetFuzzyValue(tolerance);
}
maker.Build();
if (!maker.IsDone() || maker.HasErrors()) {
    throw std::runtime_error(\"defeature: operation failed\");
}
return store(maker.Shape());",
        includes: &["BRepAlgoAPI_Defeaturing.hxx", "NCollection_List.hxx"],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "reverseShape",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "return store(get(id).Reversed());",
        includes: &[],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "simplify",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "return unifySameDomain(id);",
        includes: &[],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "filletVariable",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("solidId"), FacadeParam::ShapeId("edgeId"),
            FacadeParam::Double("startRadius"), FacadeParam::Double("endRadius"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepFilletAPI_MakeFillet maker(TopoDS::Solid(get(solidId)));
maker.Add(startRadius, endRadius, TopoDS::Edge(get(edgeId)));
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(\"filletVariable: operation failed\");
}
return store(validateFilletResult(unwrapSingletonSolid(maker.Shape()), get(solidId), \"filletVariable\", true));",
        includes: &["BRepFilletAPI_MakeFillet.hxx", "TopoDS.hxx"],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "filletBatch",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::VectorShapeIds("solidIds"),
            FacadeParam::VectorInt("edgeCounts"),
            FacadeParam::VectorShapeIds("flatEdgeIds"),
            FacadeParam::VectorDouble("radii"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (solidIds.size() != edgeCounts.size() || solidIds.size() != radii.size()) {
    throw std::runtime_error(\"filletBatch: solidIds, edgeCounts, and radii must have same length\");
}
size_t edgeOffset = 0;
size_t totalEdges = 0;
for (size_t i = 0; i < edgeCounts.size(); i++) totalEdges += static_cast<size_t>(edgeCounts[i]);
if (flatEdgeIds.size() != totalEdges) {
    throw std::runtime_error(\"filletBatch: flatEdgeIds length must equal sum of edgeCounts\");
}
BatchScope results(*this, solidIds.size());
for (size_t i = 0; i < solidIds.size(); i++) {
    std::vector<uint32_t> ids;
    std::vector<TopoDS_Edge> edges;
    for (int j = 0; j < edgeCounts[i]; j++) {
        ids.push_back(flatEdgeIds[edgeOffset + j]);
        edges.push_back(TopoDS::Edge(get(ids.back())));
    }
    results.add(buildFillet(TopoDS::Solid(get(solidIds[i])), ids, edges, {radii[i]}, {}, \"filletBatch: solid \" + std::to_string(i), true).shape);
    edgeOffset += static_cast<size_t>(edgeCounts[i]);
}
return results.take();",
        includes: &["BRepFilletAPI_MakeFillet.hxx", "TopoDS.hxx"],
        category: "modeling",
        return_type: ReturnType::VectorShapeIds,
    },
    MethodSpec {
        name: "offsetWire2D",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("wireId"), FacadeParam::Double("offset"),
            FacadeParam::Int("joinType"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
GeomAbs_JoinType jt;
switch (joinType) {
case 1: jt = GeomAbs_Intersection; break;
case 2: jt = GeomAbs_Tangent; break;
default: jt = GeomAbs_Arc; break;
}
TopoDS_Wire wire = TopoDS::Wire(get(wireId));

// BRepOffsetAPI_MakeOffset reports IsDone() == false for a wire made of a
// single edge -- drawing one line and giving it a width is the first thing
// anyone tries. Two collinear edges over the same curve succeed and produce
// the expected contour, so split the lone edge at its midpoint and let OCCT
// do the rest. Nothing here computes geometry: in particular the offset
// plane, which a single straight edge does not determine on its own, stays
// OCCT's decision.
TopoDS_Edge onlyEdge;
int edgeCount = 0;
bool wasSplit = false;
for (TopExp_Explorer edgeExp(wire, TopAbs_EDGE); edgeExp.More(); edgeExp.Next()) {
    if (edgeCount == 0) {
        onlyEdge = TopoDS::Edge(edgeExp.Current());
    }
    ++edgeCount;
}
if (edgeCount == 1) {
    Standard_Real first = 0.0, last = 0.0;
    Handle(Geom_Curve) curve = BRep_Tool::Curve(onlyEdge, first, last);
    if (!curve.IsNull()) {
        const Standard_Real mid = (first + last) * 0.5;
        BRepBuilderAPI_MakeWire mkWire;
        mkWire.Add(BRepBuilderAPI_MakeEdge(curve, first, mid).Edge());
        mkWire.Add(BRepBuilderAPI_MakeEdge(curve, mid, last).Edge());
        if (mkWire.IsDone()) {
            wire = mkWire.Wire();
            wasSplit = true;
        }
    }
}

BRepOffsetAPI_MakeOffset maker(wire, jt);
maker.Perform(offset);
if (!maker.IsDone()) {
    throw std::runtime_error(\"offsetWire2D: operation failed\");
}
if (wasSplit) {
    // The split survives into the contour as a redundant vertex on each side
    // (6 edges where 4 describe the shape). Merge them back, so the result is
    // the same whether or not the input needed splitting. Scoped to the split
    // case: collinear edges the caller built on purpose are left alone.
    ShapeUpgrade_UnifySameDomain unifier(maker.Shape(), true, true, false);
    unifier.Build();
    return store(unifier.Shape());
}
return store(maker.Shape());",
        includes: &[
            "BRepOffsetAPI_MakeOffset.hxx", "GeomAbs_JoinType.hxx", "TopoDS.hxx",
            "BRepBuilderAPI_MakeEdge.hxx", "BRepBuilderAPI_MakeWire.hxx",
            "BRep_Tool.hxx", "Geom_Curve.hxx", "TopExp_Explorer.hxx",
            "TopoDS_Edge.hxx", "TopoDS_Wire.hxx", "ShapeUpgrade_UnifySameDomain.hxx",
        ],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    // ── Transforms ────────────────────────────────────────────────
    MethodSpec {
        name: "translate",
        kind: MethodKind::SetupShape,
        params: &[
            FacadeParam::ShapeId("id"),
            FacadeParam::Double("dx"),
            FacadeParam::Double("dy"),
            FacadeParam::Double("dz"),
        ],
        occt_class: "BRepBuilderAPI_Transform",
        ctor_args: "get(id), trsf, true",
        setup_code: "gp_Trsf trsf;\ntrsf.SetTranslation(gp_Vec(dx, dy, dz));",
        includes: &["gp_Trsf.hxx", "gp_Vec.hxx"],
        category: "transforms",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "rotate",
        kind: MethodKind::SetupShape,
        params: &[
            FacadeParam::ShapeId("id"),
            FacadeParam::Double("px"),
            FacadeParam::Double("py"),
            FacadeParam::Double("pz"),
            FacadeParam::Double("dx"),
            FacadeParam::Double("dy"),
            FacadeParam::Double("dz"),
            FacadeParam::Double("angleRad"),
        ],
        occt_class: "BRepBuilderAPI_Transform",
        ctor_args: "get(id), trsf, true",
        setup_code: "gp_Trsf trsf;\ntrsf.SetRotation(gp_Ax1(gp_Pnt(px, py, pz), gp_Dir(dx, dy, dz)), angleRad);",
        includes: &["gp_Trsf.hxx", "gp_Ax1.hxx", "gp_Pnt.hxx", "gp_Dir.hxx"],
        category: "transforms",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "scale",
        kind: MethodKind::SetupShape,
        params: &[
            FacadeParam::ShapeId("id"),
            FacadeParam::Double("px"),
            FacadeParam::Double("py"),
            FacadeParam::Double("pz"),
            FacadeParam::Double("factor"),
        ],
        occt_class: "BRepBuilderAPI_Transform",
        ctor_args: "get(id), trsf, true",
        setup_code: "gp_Trsf trsf;\ntrsf.SetScale(gp_Pnt(px, py, pz), factor);",
        includes: &["gp_Trsf.hxx", "gp_Pnt.hxx"],
        category: "transforms",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "mirror",
        kind: MethodKind::SetupShape,
        params: &[
            FacadeParam::ShapeId("id"),
            FacadeParam::Double("px"),
            FacadeParam::Double("py"),
            FacadeParam::Double("pz"),
            FacadeParam::Double("nx"),
            FacadeParam::Double("ny"),
            FacadeParam::Double("nz"),
        ],
        occt_class: "BRepBuilderAPI_Transform",
        ctor_args: "get(id), trsf, true",
        setup_code: "gp_Trsf trsf;\ntrsf.SetMirror(gp_Ax2(gp_Pnt(px, py, pz), gp_Dir(nx, ny, nz)));",
        includes: &["gp_Trsf.hxx", "gp_Ax2.hxx", "gp_Pnt.hxx", "gp_Dir.hxx"],
        category: "transforms",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "copy",
        kind: MethodKind::SetupShape,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "BRepBuilderAPI_Copy",
        ctor_args: "get(id)",
        setup_code: "",
        includes: &[],
        category: "transforms",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "linearPattern",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("id"),
            FacadeParam::Double("dx"), FacadeParam::Double("dy"), FacadeParam::Double("dz"),
            FacadeParam::Double("spacing"),
            FacadeParam::Int("count"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
TopoDS_Compound compound;
TopoDS_Builder builder;
builder.MakeCompound(compound);
const auto& original = get(id);
builder.Add(compound, original);
gp_Vec step(dx, dy, dz);
step.Normalize();
step.Multiply(spacing);
for (int i = 1; i < count; i++) {
    gp_Trsf trsf;
    gp_Vec offset = step.Multiplied(static_cast<double>(i));
    trsf.SetTranslation(offset);
    BRepBuilderAPI_Transform xform(original, trsf, true);
    builder.Add(compound, xform.Shape());
}
return store(compound);",
        includes: &["TopoDS_Compound.hxx", "TopoDS_Builder.hxx", "gp_Vec.hxx", "gp_Trsf.hxx", "BRepBuilderAPI_Transform.hxx"],
        category: "transforms",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "circularPattern",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("id"),
            FacadeParam::Double("cx"), FacadeParam::Double("cy"), FacadeParam::Double("cz"),
            FacadeParam::Double("ax"), FacadeParam::Double("ay"), FacadeParam::Double("az"),
            FacadeParam::Double("angle"),
            FacadeParam::Int("count"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
TopoDS_Compound compound;
TopoDS_Builder builder;
builder.MakeCompound(compound);
const auto& original = get(id);
builder.Add(compound, original);
gp_Ax1 axis(gp_Pnt(cx, cy, cz), gp_Dir(ax, ay, az));
double stepAngle = angle / static_cast<double>(count);
for (int i = 1; i < count; i++) {
    gp_Trsf trsf;
    trsf.SetRotation(axis, stepAngle * static_cast<double>(i));
    BRepBuilderAPI_Transform xform(original, trsf, true);
    builder.Add(compound, xform.Shape());
}
return store(compound);",
        includes: &["TopoDS_Compound.hxx", "TopoDS_Builder.hxx", "gp_Ax1.hxx", "gp_Pnt.hxx", "gp_Dir.hxx", "gp_Trsf.hxx", "BRepBuilderAPI_Transform.hxx"],
        category: "transforms",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "transform",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id"), FacadeParam::VectorDouble("matrix")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (matrix.size() != 12) {
    throw std::runtime_error(\"transform: matrix must have 12 elements (3x4)\");
}
gp_Trsf trsf;
trsf.SetValues(matrix[0], matrix[1], matrix[2], matrix[3], matrix[4], matrix[5], matrix[6],
               matrix[7], matrix[8], matrix[9], matrix[10], matrix[11]);
BRepBuilderAPI_Transform maker(get(id), trsf, true);
return store(maker.Shape());",
        includes: &["gp_Trsf.hxx", "BRepBuilderAPI_Transform.hxx"],
        category: "transforms",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "located",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id"), FacadeParam::VectorDouble("matrix")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (matrix.size() != 12) {
    throw std::runtime_error(\"located: matrix must have 12 elements (3x4)\");
}
gp_Trsf trsf;
trsf.SetValues(matrix[0], matrix[1], matrix[2], matrix[3], matrix[4], matrix[5], matrix[6],
               matrix[7], matrix[8], matrix[9], matrix[10], matrix[11]);
TopLoc_Location loc(trsf);
return store(get(id).Moved(loc));",
        includes: &["gp_Trsf.hxx", "TopLoc_Location.hxx"],
        category: "transforms",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "generalTransform",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id"), FacadeParam::VectorDouble("matrix")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (matrix.size() != 12) {
    throw std::runtime_error(\"generalTransform: matrix must have 12 elements (3x4)\");
}
gp_GTrsf gt;
gt.SetValue(1, 1, matrix[0]); gt.SetValue(1, 2, matrix[1]); gt.SetValue(1, 3, matrix[2]); gt.SetValue(1, 4, matrix[3]);
gt.SetValue(2, 1, matrix[4]); gt.SetValue(2, 2, matrix[5]); gt.SetValue(2, 3, matrix[6]); gt.SetValue(2, 4, matrix[7]);
gt.SetValue(3, 1, matrix[8]); gt.SetValue(3, 2, matrix[9]); gt.SetValue(3, 3, matrix[10]); gt.SetValue(3, 4, matrix[11]);
// BRepTools_GTrsfModification bakes a face's location into the cached mesh nodes and
// BRepTools_Modifier re-applies it to the rebuilt face, so a located face's mesh (e.g. a
// prism's top cap) lands at twice its offset. Drop the mesh so the result re-tessellates.
// Geometry can stay shared: the GTrsf modification copies it before transforming.
BRepBuilderAPI_Copy copier(get(id), false, false);
BRepBuilderAPI_GTransform maker(copier.Shape(), gt, true);
if (!maker.IsDone()) {
    throw std::runtime_error(\"generalTransform: transform failed\");
}
const TopoDS_Shape result = maker.Shape();
unwrapEdgeCurves(result);
return store(result);",
        includes: &["gp_GTrsf.hxx", "BRepBuilderAPI_Copy.hxx", "BRepBuilderAPI_GTransform.hxx"],
        category: "transforms",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "translateBatch",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::VectorShapeIds("ids"), FacadeParam::VectorDouble("offsets")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (offsets.size() != ids.size() * 3) {
    throw std::runtime_error(\"translateBatch: offsets must have 3 * ids.size() elements\");
}
BatchScope results(*this, ids.size());
for (size_t i = 0; i < ids.size(); i++) {
    gp_Trsf trsf;
    trsf.SetTranslation(gp_Vec(offsets[i * 3], offsets[i * 3 + 1], offsets[i * 3 + 2]));
    BRepBuilderAPI_Transform maker(get(ids[i]), trsf, true);
    results.add(maker.Shape());
}
return results.take();",
        includes: &["gp_Trsf.hxx", "gp_Vec.hxx", "BRepBuilderAPI_Transform.hxx"],
        category: "transforms",
        return_type: ReturnType::VectorShapeIds,
    },
    MethodSpec {
        name: "composeTransform",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::VectorDouble("m1"), FacadeParam::VectorDouble("m2")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (m1.size() != 12 || m2.size() != 12) {
    throw std::runtime_error(\"composeTransform: each matrix must have 12 elements\");
}
gp_Trsf t1, t2;
t1.SetValues(m1[0], m1[1], m1[2], m1[3], m1[4], m1[5], m1[6], m1[7], m1[8], m1[9], m1[10], m1[11]);
t2.SetValues(m2[0], m2[1], m2[2], m2[3], m2[4], m2[5], m2[6], m2[7], m2[8], m2[9], m2[10], m2[11]);
gp_Trsf result = t1.Multiplied(t2);
return {result.Value(1, 1), result.Value(1, 2), result.Value(1, 3), result.Value(1, 4),
        result.Value(2, 1), result.Value(2, 2), result.Value(2, 3), result.Value(2, 4),
        result.Value(3, 1), result.Value(3, 2), result.Value(3, 3), result.Value(3, 4)};",
        includes: &["gp_Trsf.hxx"],
        category: "transforms",
        return_type: ReturnType::VectorDouble,
    },
    MethodSpec {
        name: "transformBatch",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::VectorShapeIds("ids"), FacadeParam::VectorDouble("matrices")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (matrices.size() != ids.size() * 12) {
    throw std::runtime_error(\"transformBatch: matrices must have 12 * ids.size() elements\");
}
BatchScope results(*this, ids.size());
for (size_t i = 0; i < ids.size(); i++) {
    size_t o = i * 12;
    gp_Trsf trsf;
    trsf.SetValues(matrices[o], matrices[o+1], matrices[o+2], matrices[o+3],
                   matrices[o+4], matrices[o+5], matrices[o+6], matrices[o+7],
                   matrices[o+8], matrices[o+9], matrices[o+10], matrices[o+11]);
    BRepBuilderAPI_Transform maker(get(ids[i]), trsf, true);
    if (!maker.IsDone()) throw std::runtime_error(\"transformBatch: failed on shape \" + std::to_string(i));
    results.add(maker.Shape());
}
return results.take();",
        includes: &["gp_Trsf.hxx", "BRepBuilderAPI_Transform.hxx"],
        category: "transforms",
        return_type: ReturnType::VectorShapeIds,
    },
    MethodSpec {
        name: "rotateBatch",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::VectorShapeIds("ids"), FacadeParam::VectorDouble("params")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (params.size() != ids.size() * 7) {
    throw std::runtime_error(\"rotateBatch: params must have 7 * ids.size() elements (px,py,pz,dx,dy,dz,angle)\");
}
BatchScope results(*this, ids.size());
for (size_t i = 0; i < ids.size(); i++) {
    size_t o = i * 7;
    gp_Trsf trsf;
    trsf.SetRotation(gp_Ax1(gp_Pnt(params[o], params[o+1], params[o+2]),
                             gp_Dir(params[o+3], params[o+4], params[o+5])), params[o+6]);
    BRepBuilderAPI_Transform maker(get(ids[i]), trsf, true);
    results.add(maker.Shape());
}
return results.take();",
        includes: &["gp_Trsf.hxx", "gp_Ax1.hxx", "gp_Pnt.hxx", "gp_Dir.hxx", "BRepBuilderAPI_Transform.hxx"],
        category: "transforms",
        return_type: ReturnType::VectorShapeIds,
    },
    MethodSpec {
        name: "scaleBatch",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::VectorShapeIds("ids"), FacadeParam::VectorDouble("params")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (params.size() != ids.size() * 4) {
    throw std::runtime_error(\"scaleBatch: params must have 4 * ids.size() elements (px,py,pz,factor)\");
}
BatchScope results(*this, ids.size());
for (size_t i = 0; i < ids.size(); i++) {
    size_t o = i * 4;
    gp_Trsf trsf;
    trsf.SetScale(gp_Pnt(params[o], params[o+1], params[o+2]), params[o+3]);
    BRepBuilderAPI_Transform maker(get(ids[i]), trsf, true);
    results.add(maker.Shape());
}
return results.take();",
        includes: &["gp_Trsf.hxx", "gp_Pnt.hxx", "BRepBuilderAPI_Transform.hxx"],
        category: "transforms",
        return_type: ReturnType::VectorShapeIds,
    },
    MethodSpec {
        name: "mirrorBatch",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::VectorShapeIds("ids"), FacadeParam::VectorDouble("params")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (params.size() != ids.size() * 6) {
    throw std::runtime_error(\"mirrorBatch: params must have 6 * ids.size() elements (px,py,pz,nx,ny,nz)\");
}
BatchScope results(*this, ids.size());
for (size_t i = 0; i < ids.size(); i++) {
    size_t o = i * 6;
    gp_Trsf trsf;
    trsf.SetMirror(gp_Ax2(gp_Pnt(params[o], params[o+1], params[o+2]),
                           gp_Dir(params[o+3], params[o+4], params[o+5])));
    BRepBuilderAPI_Transform maker(get(ids[i]), trsf, true);
    results.add(maker.Shape());
}
return results.take();",
        includes: &["gp_Trsf.hxx", "gp_Ax2.hxx", "gp_Pnt.hxx", "gp_Dir.hxx", "BRepBuilderAPI_Transform.hxx"],
        category: "transforms",
        return_type: ReturnType::VectorShapeIds,
    },
    // ── Construction ────────────────────────────────────────────
    MethodSpec {
        name: "makeVertex",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::Double("x"),
            FacadeParam::Double("y"),
            FacadeParam::Double("z"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepBuilderAPI_MakeVertex maker(gp_Pnt(x, y, z));
return store(maker.Shape());",
        includes: &["BRepBuilderAPI_MakeVertex.hxx", "gp_Pnt.hxx"],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeEdge",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("v1"), FacadeParam::ShapeId("v2")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepBuilderAPI_MakeEdge maker(TopoDS::Vertex(get(v1)), TopoDS::Vertex(get(v2)));
if (!maker.IsDone()) {
    throw std::runtime_error(\"makeEdge: construction failed\");
}
return store(maker.Shape());",
        includes: &["BRepBuilderAPI_MakeEdge.hxx", "TopoDS.hxx"],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeWire",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::VectorShapeIds("edgeIds")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepBuilderAPI_MakeWire maker;
for (uint32_t eid : edgeIds) {
    maker.Add(TopoDS::Edge(get(eid)));
    // If Add fails partway, try continuing — the wire may still be usable
}
if (maker.IsDone()) {
    return store(maker.Shape());
}
// Fallback: try with increased tolerance via ShapeFix_Wire
// Build a wire from edges directly and let ShapeFix close gaps
BRep_Builder builder;
TopoDS_Wire rawWire;
builder.MakeWire(rawWire);
for (uint32_t eid : edgeIds) {
    builder.Add(rawWire, TopoDS::Edge(get(eid)));
}
ShapeFix_Wire fixer(rawWire, TopoDS_Face(), 1e-3);
fixer.FixConnected();
fixer.FixReorder();
if (fixer.Wire().IsNull()) {
    throw std::runtime_error(\"makeWire: construction failed (even with ShapeFix)\");
}
return store(fixer.Wire());",
        includes: &[
            "BRepBuilderAPI_MakeWire.hxx", "TopoDS.hxx", "BRep_Builder.hxx",
            "TopoDS_Wire.hxx", "ShapeFix_Wire.hxx",
        ],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeFace",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("wireId")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepBuilderAPI_MakeFace maker(TopoDS::Wire(get(wireId)));
if (!maker.IsDone()) {
    throw std::runtime_error(\"makeFace: construction failed\");
}
return store(maker.Shape());",
        includes: &["BRepBuilderAPI_MakeFace.hxx", "TopoDS.hxx"],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeFaceOnSurface",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("faceId"), FacadeParam::ShapeId("wireId")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
// Extract surface from existing face, build new face with wire on that surface
Handle(Geom_Surface) surface = BRep_Tool::Surface(TopoDS::Face(get(faceId)));
BRepBuilderAPI_MakeFace maker(surface, TopoDS::Wire(get(wireId)), true);
if (!maker.IsDone()) {
    throw std::runtime_error(\"makeFaceOnSurface: construction failed\");
}
return store(maker.Shape());",
        includes: &[
            "BRepBuilderAPI_MakeFace.hxx", "BRep_Tool.hxx", "Geom_Surface.hxx", "TopoDS.hxx",
        ],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeSolid",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("shellId")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(shellId);
// If already a solid, return as-is
if (shape.ShapeType() == TopAbs_SOLID) {
    return store(shape);
}
// If a compound, try to find a shell inside
if (shape.ShapeType() == TopAbs_COMPOUND) {
    for (TopExp_Explorer ex(shape, TopAbs_SHELL); ex.More(); ex.Next()) {
        BRepBuilderAPI_MakeSolid maker(TopoDS::Shell(ex.Current()));
        if (maker.IsDone()) {
            return store(maker.Shape());
        }
    }
    throw std::runtime_error(\"makeSolid: compound has no valid shell\");
}
BRepBuilderAPI_MakeSolid maker(TopoDS::Shell(shape));
if (!maker.IsDone()) {
    throw std::runtime_error(\"makeSolid: construction failed\");
}
return store(maker.Shape());",
        includes: &[
            "BRepBuilderAPI_MakeSolid.hxx", "TopExp_Explorer.hxx", "TopoDS.hxx",
        ],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "sew",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::VectorShapeIds("shapeIds"),
            FacadeParam::Double("tolerance"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepBuilderAPI_Sewing sewer(tolerance);
for (uint32_t sid : shapeIds) {
    sewer.Add(get(sid));
}
sewer.Perform();
TopoDS_Shape sewn = sewer.SewedShape();
if (sewn.IsNull()) {
    throw std::runtime_error(\"sew: sewing produced no shape\");
}
return store(sewn);",
        includes: &["BRepBuilderAPI_Sewing.hxx"],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeCompound",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::VectorShapeIds("shapeIds")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
TopoDS_Compound compound;
TopoDS_Builder builder;
builder.MakeCompound(compound);
for (uint32_t sid : shapeIds) {
    builder.Add(compound, get(sid));
}
return store(compound);",
        includes: &["TopoDS_Compound.hxx", "TopoDS_Builder.hxx"],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeLineEdge",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::Double("x1"), FacadeParam::Double("y1"), FacadeParam::Double("z1"),
            FacadeParam::Double("x2"), FacadeParam::Double("y2"), FacadeParam::Double("z2"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepBuilderAPI_MakeEdge maker(gp_Pnt(x1, y1, z1), gp_Pnt(x2, y2, z2));
if (!maker.IsDone()) {
    throw std::runtime_error(\"makeLineEdge: construction failed\");
}
return store(maker.Shape());",
        includes: &["BRepBuilderAPI_MakeEdge.hxx", "gp_Pnt.hxx"],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeCircleEdge",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::Double("cx"), FacadeParam::Double("cy"), FacadeParam::Double("cz"),
            FacadeParam::Double("nx"), FacadeParam::Double("ny"), FacadeParam::Double("nz"),
            FacadeParam::Double("radius"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
gp_Ax2 axis(gp_Pnt(cx, cy, cz), gp_Dir(nx, ny, nz));
gp_Circ circle(axis, radius);
BRepBuilderAPI_MakeEdge maker(circle);
if (!maker.IsDone()) {
    throw std::runtime_error(\"makeCircleEdge: construction failed\");
}
return store(maker.Shape());",
        includes: &["BRepBuilderAPI_MakeEdge.hxx", "gp_Ax2.hxx", "gp_Pnt.hxx", "gp_Dir.hxx", "gp_Circ.hxx"],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeCircleEdgeOriented",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::Double("cx"), FacadeParam::Double("cy"), FacadeParam::Double("cz"),
            FacadeParam::Double("nx"), FacadeParam::Double("ny"), FacadeParam::Double("nz"),
            FacadeParam::Double("xx"), FacadeParam::Double("xy"), FacadeParam::Double("xz"),
            FacadeParam::Double("radius"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
for (double value : {cx, cy, cz, nx, ny, nz, xx, xy, xz, radius}) {
    if (!std::isfinite(value)) throw std::runtime_error(\"makeCircleEdgeOriented: every value must be finite\");
}
if (gp_Vec(nx, ny, nz).Magnitude() <= gp::Resolution()) {
    throw std::runtime_error(\"makeCircleEdgeOriented: the normal is zero\");
}
if (gp_Vec(xx, xy, xz).Magnitude() <= gp::Resolution()) {
    throw std::runtime_error(\"makeCircleEdgeOriented: xDir is zero\");
}
if (radius <= 0.0) {
    throw std::runtime_error(\"makeCircleEdgeOriented: the radius must be positive\");
}
gp_Dir normal(nx, ny, nz);
gp_Dir xDir(xx, xy, xz);
if (normal.IsParallel(xDir, Precision::Angular())) {
    throw std::runtime_error(\"makeCircleEdgeOriented: xDir is parallel to the normal\");
}
BRepBuilderAPI_MakeEdge maker(gp_Circ(gp_Ax2(gp_Pnt(cx, cy, cz), normal, xDir), radius));
if (!maker.IsDone()) {
    throw std::runtime_error(\"makeCircleEdgeOriented: construction failed\");
}
return store(maker.Shape());",
        includes: &[
            "BRepBuilderAPI_MakeEdge.hxx", "gp_Ax2.hxx", "gp_Pnt.hxx", "gp_Dir.hxx",
            "gp_Vec.hxx", "gp.hxx", "gp_Circ.hxx", "Precision.hxx",
        ],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeCircleArc",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::Double("cx"), FacadeParam::Double("cy"), FacadeParam::Double("cz"),
            FacadeParam::Double("nx"), FacadeParam::Double("ny"), FacadeParam::Double("nz"),
            FacadeParam::Double("radius"),
            FacadeParam::Double("startAngle"), FacadeParam::Double("endAngle"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
gp_Ax2 axis(gp_Pnt(cx, cy, cz), gp_Dir(nx, ny, nz));
gp_Circ circle(axis, radius);
Handle(Geom_TrimmedCurve) arc =
    new Geom_TrimmedCurve(new Geom_Circle(circle), startAngle, endAngle);
BRepBuilderAPI_MakeEdge maker(arc);
if (!maker.IsDone()) {
    throw std::runtime_error(\"makeCircleArc: construction failed\");
}
return store(maker.Shape());",
        includes: &[
            "BRepBuilderAPI_MakeEdge.hxx", "gp_Ax2.hxx", "gp_Pnt.hxx", "gp_Dir.hxx",
            "gp_Circ.hxx", "Geom_TrimmedCurve.hxx", "Geom_Circle.hxx",
        ],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeArcEdge",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::Double("x1"), FacadeParam::Double("y1"), FacadeParam::Double("z1"),
            FacadeParam::Double("x2"), FacadeParam::Double("y2"), FacadeParam::Double("z2"),
            FacadeParam::Double("x3"), FacadeParam::Double("y3"), FacadeParam::Double("z3"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
GC_MakeArcOfCircle arc(gp_Pnt(x1, y1, z1), gp_Pnt(x2, y2, z2), gp_Pnt(x3, y3, z3));
if (!arc.IsDone()) {
    throw std::runtime_error(\"makeArcEdge: construction failed\");
}
BRepBuilderAPI_MakeEdge maker(arc.Value());
if (!maker.IsDone()) {
    throw std::runtime_error(\"makeArcEdge: edge construction failed\");
}
return store(maker.Shape());",
        includes: &["GC_MakeArcOfCircle.hxx", "BRepBuilderAPI_MakeEdge.hxx", "gp_Pnt.hxx"],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeEllipseEdge",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::Double("cx"), FacadeParam::Double("cy"), FacadeParam::Double("cz"),
            FacadeParam::Double("nx"), FacadeParam::Double("ny"), FacadeParam::Double("nz"),
            FacadeParam::Double("majorRadius"), FacadeParam::Double("minorRadius"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
gp_Ax2 axis(gp_Pnt(cx, cy, cz), gp_Dir(nx, ny, nz));
gp_Elips ellipse(axis, majorRadius, minorRadius);
BRepBuilderAPI_MakeEdge maker(ellipse);
if (!maker.IsDone()) {
    throw std::runtime_error(\"makeEllipseEdge: construction failed\");
}
return store(maker.Shape());",
        includes: &["BRepBuilderAPI_MakeEdge.hxx", "gp_Ax2.hxx", "gp_Pnt.hxx", "gp_Dir.hxx", "gp_Elips.hxx"],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeBezierEdge",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::VectorDouble("flatPoints")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
int nPts = static_cast<int>(flatPoints.size()) / 3;
if (nPts < 2) {
    throw std::runtime_error(\"makeBezierEdge: need at least 2 points\");
}
NCollection_Array1<gp_Pnt> poles(1, nPts);
for (int i = 0; i < nPts; i++) {
    poles.SetValue(i + 1,
                   gp_Pnt(flatPoints[i * 3], flatPoints[i * 3 + 1], flatPoints[i * 3 + 2]));
}
Handle(Geom_BezierCurve) curve = new Geom_BezierCurve(poles);
BRepBuilderAPI_MakeEdge maker(curve);
if (!maker.IsDone()) {
    throw std::runtime_error(\"makeBezierEdge: construction failed\");
}
return store(maker.Shape());",
        includes: &[
            "BRepBuilderAPI_MakeEdge.hxx", "NCollection_Array1.hxx",
            "gp_Pnt.hxx", "Geom_BezierCurve.hxx",
        ],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeBSplineEdge",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::VectorDouble("poles"),
            FacadeParam::VectorDouble("weights"),
            FacadeParam::VectorDouble("knots"),
            FacadeParam::VectorInt("multiplicities"),
            FacadeParam::Int("degree"),
            FacadeParam::Bool("periodic"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
int nPoles = static_cast<int>(poles.size()) / 3;
if (nPoles < 2) {
    throw std::runtime_error(\"makeBSplineEdge: need at least 2 poles\");
}
int nKnots = static_cast<int>(knots.size());
if (nKnots < 2 || static_cast<int>(multiplicities.size()) != nKnots) {
    throw std::runtime_error(\"makeBSplineEdge: knots and multiplicities must be the same non-trivial length\");
}
if (!weights.empty() && static_cast<int>(weights.size()) != nPoles) {
    throw std::runtime_error(\"makeBSplineEdge: weights length must match pole count\");
}
NCollection_Array1<gp_Pnt> polesArr(1, nPoles);
for (int i = 0; i < nPoles; i++) {
    polesArr.SetValue(i + 1, gp_Pnt(poles[i * 3], poles[i * 3 + 1], poles[i * 3 + 2]));
}
NCollection_Array1<double> knotsArr(1, nKnots);
NCollection_Array1<int> multsArr(1, nKnots);
for (int i = 0; i < nKnots; i++) {
    knotsArr.SetValue(i + 1, knots[i]);
    multsArr.SetValue(i + 1, multiplicities[i]);
}
bool rational = false;
for (double w : weights) {
    if (std::abs(w - 1.0) > Precision::Confusion()) {
        rational = true;
        break;
    }
}
Handle(Geom_BSplineCurve) curve;
if (rational) {
    NCollection_Array1<double> weightsArr(1, nPoles);
    for (int i = 0; i < nPoles; i++) {
        weightsArr.SetValue(i + 1, weights[i]);
    }
    curve = new Geom_BSplineCurve(polesArr, weightsArr, knotsArr, multsArr, degree, periodic);
} else {
    curve = new Geom_BSplineCurve(polesArr, knotsArr, multsArr, degree, periodic);
}
BRepBuilderAPI_MakeEdge maker(curve);
if (!maker.IsDone()) {
    throw std::runtime_error(\"makeBSplineEdge: edge construction failed\");
}
return store(maker.Shape());",
        includes: &[
            "BRepBuilderAPI_MakeEdge.hxx", "Geom_BSplineCurve.hxx",
            "NCollection_Array1.hxx", "Precision.hxx", "cmath", "gp_Pnt.hxx",
        ],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeEllipseArc",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::Double("cx"), FacadeParam::Double("cy"), FacadeParam::Double("cz"),
            FacadeParam::Double("nx"), FacadeParam::Double("ny"), FacadeParam::Double("nz"),
            FacadeParam::Double("majorRadius"), FacadeParam::Double("minorRadius"),
            FacadeParam::Double("startAngle"), FacadeParam::Double("endAngle"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
gp_Ax2 axis(gp_Pnt(cx, cy, cz), gp_Dir(nx, ny, nz));
gp_Elips ellipse(axis, majorRadius, minorRadius);
Handle(Geom_TrimmedCurve) arc =
    new Geom_TrimmedCurve(new Geom_Ellipse(ellipse), startAngle, endAngle);
BRepBuilderAPI_MakeEdge maker(arc);
if (!maker.IsDone()) {
    throw std::runtime_error(\"makeEllipseArc: construction failed\");
}
return store(maker.Shape());",
        includes: &[
            "BRepBuilderAPI_MakeEdge.hxx", "gp_Ax2.hxx", "gp_Pnt.hxx", "gp_Dir.hxx",
            "gp_Elips.hxx", "Geom_TrimmedCurve.hxx", "Geom_Ellipse.hxx",
        ],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeEllipseArcOriented",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::Double("cx"), FacadeParam::Double("cy"), FacadeParam::Double("cz"),
            FacadeParam::Double("nx"), FacadeParam::Double("ny"), FacadeParam::Double("nz"),
            FacadeParam::Double("xx"), FacadeParam::Double("xy"), FacadeParam::Double("xz"),
            FacadeParam::Double("majorRadius"), FacadeParam::Double("minorRadius"),
            FacadeParam::Double("startAngle"), FacadeParam::Double("endAngle"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
gp_Dir normal(nx, ny, nz);
gp_Dir xDir(xx, xy, xz);
if (normal.IsParallel(xDir, Precision::Angular())) {
    throw std::runtime_error(\"makeEllipseArcOriented: xDir is parallel to the normal\");
}
gp_Ax2 axis(gp_Pnt(cx, cy, cz), normal, xDir);
gp_Elips ellipse(axis, majorRadius, minorRadius);
Handle(Geom_TrimmedCurve) arc =
    new Geom_TrimmedCurve(new Geom_Ellipse(ellipse), startAngle, endAngle);
BRepBuilderAPI_MakeEdge maker(arc);
if (!maker.IsDone()) {
    throw std::runtime_error(\"makeEllipseArcOriented: construction failed\");
}
return store(maker.Shape());",
        includes: &[
            "BRepBuilderAPI_MakeEdge.hxx", "gp_Ax2.hxx", "gp_Pnt.hxx", "gp_Dir.hxx",
            "gp_Elips.hxx", "Geom_TrimmedCurve.hxx", "Geom_Ellipse.hxx", "Precision.hxx",
        ],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeHyperbolaArc",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::Double("cx"), FacadeParam::Double("cy"), FacadeParam::Double("cz"),
            FacadeParam::Double("nx"), FacadeParam::Double("ny"), FacadeParam::Double("nz"),
            FacadeParam::Double("majorRadius"), FacadeParam::Double("minorRadius"),
            FacadeParam::Double("startParam"), FacadeParam::Double("endParam"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
for (double value : {cx, cy, cz, nx, ny, nz, majorRadius, minorRadius, startParam, endParam}) {
    if (!std::isfinite(value)) throw std::runtime_error(\"makeHyperbolaArc: every value must be finite\");
}
if (gp_Vec(nx, ny, nz).Magnitude() <= gp::Resolution()) {
    throw std::runtime_error(\"makeHyperbolaArc: the normal is zero\");
}
if (majorRadius <= 0.0 || minorRadius <= 0.0) {
    throw std::runtime_error(\"makeHyperbolaArc: radii must be positive\");
}
if (startParam >= endParam) {
    throw std::runtime_error(\"makeHyperbolaArc: startParam must be < endParam\");
}
gp_Ax2 axis(gp_Pnt(cx, cy, cz), gp_Dir(nx, ny, nz));
gp_Hypr hyperbola(axis, majorRadius, minorRadius);
Handle(Geom_TrimmedCurve) arc =
    new Geom_TrimmedCurve(new Geom_Hyperbola(hyperbola), startParam, endParam);
for (const gp_Pnt& end : {arc->StartPoint(), arc->EndPoint()}) {
    if (!std::isfinite(end.X()) || !std::isfinite(end.Y()) || !std::isfinite(end.Z())) {
        throw std::runtime_error(\"makeHyperbolaArc: the arc ends overflow; use smaller parameters\");
    }
}
BRepBuilderAPI_MakeEdge maker(arc);
if (!maker.IsDone()) {
    throw std::runtime_error(\"makeHyperbolaArc: construction failed\");
}
return store(maker.Shape());",
        includes: &[
            "BRepBuilderAPI_MakeEdge.hxx", "gp_Ax2.hxx", "gp_Pnt.hxx", "gp_Dir.hxx",
            "gp_Vec.hxx", "gp.hxx", "gp_Hypr.hxx", "Geom_TrimmedCurve.hxx", "Geom_Hyperbola.hxx",
        ],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeHyperbolaArcOriented",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::Double("cx"), FacadeParam::Double("cy"), FacadeParam::Double("cz"),
            FacadeParam::Double("nx"), FacadeParam::Double("ny"), FacadeParam::Double("nz"),
            FacadeParam::Double("xx"), FacadeParam::Double("xy"), FacadeParam::Double("xz"),
            FacadeParam::Double("majorRadius"), FacadeParam::Double("minorRadius"),
            FacadeParam::Double("startParam"), FacadeParam::Double("endParam"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
for (double value : {cx, cy, cz, nx, ny, nz, xx, xy, xz, majorRadius, minorRadius, startParam, endParam}) {
    if (!std::isfinite(value)) throw std::runtime_error(\"makeHyperbolaArcOriented: every value must be finite\");
}
if (gp_Vec(nx, ny, nz).Magnitude() <= gp::Resolution()) {
    throw std::runtime_error(\"makeHyperbolaArcOriented: the normal is zero\");
}
if (gp_Vec(xx, xy, xz).Magnitude() <= gp::Resolution()) {
    throw std::runtime_error(\"makeHyperbolaArcOriented: xDir is zero\");
}
if (majorRadius <= 0.0 || minorRadius <= 0.0) {
    throw std::runtime_error(\"makeHyperbolaArcOriented: radii must be positive\");
}
if (startParam >= endParam) {
    throw std::runtime_error(\"makeHyperbolaArcOriented: startParam must be < endParam\");
}
gp_Dir normal(nx, ny, nz);
gp_Dir xDir(xx, xy, xz);
if (normal.IsParallel(xDir, Precision::Angular())) {
    throw std::runtime_error(\"makeHyperbolaArcOriented: xDir is parallel to the normal\");
}
gp_Ax2 axis(gp_Pnt(cx, cy, cz), normal, xDir);
gp_Hypr hyperbola(axis, majorRadius, minorRadius);
Handle(Geom_TrimmedCurve) arc =
    new Geom_TrimmedCurve(new Geom_Hyperbola(hyperbola), startParam, endParam);
for (const gp_Pnt& end : {arc->StartPoint(), arc->EndPoint()}) {
    if (!std::isfinite(end.X()) || !std::isfinite(end.Y()) || !std::isfinite(end.Z())) {
        throw std::runtime_error(\"makeHyperbolaArcOriented: the arc ends overflow; use smaller parameters\");
    }
}
BRepBuilderAPI_MakeEdge maker(arc);
if (!maker.IsDone()) {
    throw std::runtime_error(\"makeHyperbolaArcOriented: construction failed\");
}
return store(maker.Shape());",
        includes: &[
            "BRepBuilderAPI_MakeEdge.hxx", "gp_Ax2.hxx", "gp_Pnt.hxx", "gp_Dir.hxx",
            "gp_Vec.hxx", "gp.hxx", "gp_Hypr.hxx", "Geom_TrimmedCurve.hxx", "Geom_Hyperbola.hxx", "Precision.hxx",
        ],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeParabolaArc",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::Double("vx"), FacadeParam::Double("vy"), FacadeParam::Double("vz"),
            FacadeParam::Double("nx"), FacadeParam::Double("ny"), FacadeParam::Double("nz"),
            FacadeParam::Double("focal"),
            FacadeParam::Double("startParam"), FacadeParam::Double("endParam"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
for (double value : {vx, vy, vz, nx, ny, nz, focal, startParam, endParam}) {
    if (!std::isfinite(value)) throw std::runtime_error(\"makeParabolaArc: every value must be finite\");
}
if (gp_Vec(nx, ny, nz).Magnitude() <= gp::Resolution()) {
    throw std::runtime_error(\"makeParabolaArc: the normal is zero\");
}
if (focal <= 0.0) {
    throw std::runtime_error(\"makeParabolaArc: focal must be positive\");
}
if (startParam >= endParam) {
    throw std::runtime_error(\"makeParabolaArc: startParam must be < endParam\");
}
gp_Ax2 axis(gp_Pnt(vx, vy, vz), gp_Dir(nx, ny, nz));
gp_Parab parabola(axis, focal);
Handle(Geom_TrimmedCurve) arc =
    new Geom_TrimmedCurve(new Geom_Parabola(parabola), startParam, endParam);
BRepBuilderAPI_MakeEdge maker(arc);
if (!maker.IsDone()) {
    throw std::runtime_error(\"makeParabolaArc: construction failed\");
}
return store(maker.Shape());",
        includes: &[
            "BRepBuilderAPI_MakeEdge.hxx", "gp_Ax2.hxx", "gp_Pnt.hxx", "gp_Dir.hxx",
            "gp_Vec.hxx", "gp.hxx", "gp_Parab.hxx", "Geom_TrimmedCurve.hxx", "Geom_Parabola.hxx",
        ],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeParabolaArcOriented",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::Double("vx"), FacadeParam::Double("vy"), FacadeParam::Double("vz"),
            FacadeParam::Double("nx"), FacadeParam::Double("ny"), FacadeParam::Double("nz"),
            FacadeParam::Double("xx"), FacadeParam::Double("xy"), FacadeParam::Double("xz"),
            FacadeParam::Double("focal"),
            FacadeParam::Double("startParam"), FacadeParam::Double("endParam"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
for (double value : {vx, vy, vz, nx, ny, nz, xx, xy, xz, focal, startParam, endParam}) {
    if (!std::isfinite(value)) throw std::runtime_error(\"makeParabolaArcOriented: every value must be finite\");
}
if (gp_Vec(nx, ny, nz).Magnitude() <= gp::Resolution()) {
    throw std::runtime_error(\"makeParabolaArcOriented: the normal is zero\");
}
if (gp_Vec(xx, xy, xz).Magnitude() <= gp::Resolution()) {
    throw std::runtime_error(\"makeParabolaArcOriented: xDir is zero\");
}
if (focal <= 0.0) {
    throw std::runtime_error(\"makeParabolaArcOriented: focal must be positive\");
}
if (startParam >= endParam) {
    throw std::runtime_error(\"makeParabolaArcOriented: startParam must be < endParam\");
}
gp_Dir normal(nx, ny, nz);
gp_Dir xDir(xx, xy, xz);
if (normal.IsParallel(xDir, Precision::Angular())) {
    throw std::runtime_error(\"makeParabolaArcOriented: xDir is parallel to the normal\");
}
gp_Ax2 axis(gp_Pnt(vx, vy, vz), normal, xDir);
gp_Parab parabola(axis, focal);
Handle(Geom_TrimmedCurve) arc =
    new Geom_TrimmedCurve(new Geom_Parabola(parabola), startParam, endParam);
BRepBuilderAPI_MakeEdge maker(arc);
if (!maker.IsDone()) {
    throw std::runtime_error(\"makeParabolaArcOriented: construction failed\");
}
return store(maker.Shape());",
        includes: &[
            "BRepBuilderAPI_MakeEdge.hxx", "gp_Ax2.hxx", "gp_Pnt.hxx", "gp_Dir.hxx",
            "gp_Vec.hxx", "gp.hxx", "gp_Parab.hxx", "Geom_TrimmedCurve.hxx", "Geom_Parabola.hxx", "Precision.hxx",
        ],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeHelixWire",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::Double("px"), FacadeParam::Double("py"), FacadeParam::Double("pz"),
            FacadeParam::Double("dx"), FacadeParam::Double("dy"), FacadeParam::Double("dz"),
            FacadeParam::Double("pitch"), FacadeParam::Double("height"), FacadeParam::Double("radius"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
gp_Ax3 ax3(gp_Pnt(px, py, pz), gp_Dir(dx, dy, dz));
Handle(Geom_CylindricalSurface) cylinder = new Geom_CylindricalSurface(ax3, radius);

// A helix on a cylindrical surface is a 2D line: u = t, v = pitch/(2*pi) * t
double slope = pitch / (2.0 * M_PI);
double nTurns = height / pitch;
// gp_Dir2d normalizes (1, slope) to unit length, so advancing the edge
// parameter by t moves only t / sqrt(1 + slope^2) along u (the angle). Scale
// the parameter range by that length so the edge actually sweeps nTurns full
// turns and the full height instead of falling short.
double dirLen = std::sqrt(1.0 + slope * slope);
double uMax = nTurns * 2.0 * M_PI * dirLen;

Handle(Geom2d_Line) line2d = new Geom2d_Line(gp_Pnt2d(0, 0), gp_Dir2d(1, slope));

BRepBuilderAPI_MakeEdge edgeMaker(line2d, cylinder, 0.0, uMax);
if (!edgeMaker.IsDone()) {
    throw std::runtime_error(\"makeHelixWire: edge construction failed\");
}
BRepBuilderAPI_MakeWire wireMaker(edgeMaker.Edge());
if (!wireMaker.IsDone()) {
    throw std::runtime_error(\"makeHelixWire: wire construction failed\");
}
// The edge carries only the pcurve on the cylinder. Algorithms that read the
// 3D curve — sweeps above all — fail outright without this, and MaxSegment
// has to clear 30 for the approximation of a multi-turn helix to converge.
TopoDS_Shape wire = wireMaker.Shape();
if (!BRepLib::BuildCurves3d(wire, 1.0e-6, GeomAbs_C1, 14, 2000)) {
    throw std::runtime_error(\"makeHelixWire: 3D curve approximation failed\");
}
return store(wire);",
        includes: &[
            "gp_Ax3.hxx", "gp_Pnt.hxx", "gp_Dir.hxx",
            "Geom_CylindricalSurface.hxx", "Geom2d_Line.hxx",
            "gp_Pnt2d.hxx", "gp_Dir2d.hxx",
            "BRepBuilderAPI_MakeEdge.hxx", "BRepBuilderAPI_MakeWire.hxx",
            "BRepLib.hxx", "GeomAbs_Shape.hxx", "TopoDS_Shape.hxx",
        ],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeHelixWireHanded",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::Double("px"), FacadeParam::Double("py"), FacadeParam::Double("pz"),
            FacadeParam::Double("dx"), FacadeParam::Double("dy"), FacadeParam::Double("dz"),
            FacadeParam::Double("pitch"), FacadeParam::Double("height"), FacadeParam::Double("radius"),
            FacadeParam::Bool("leftHanded"),
        ],
        occt_class: "",
        ctor_args: "",
        // makeHelixWire with the handedness its callers could not express. It
        // stays as it is: its Embind arity is load-bearing for callers that
        // bind the raw kernel rather than the TS wrapper.
        //
        // leftHanded reverses the sense of u only, so the curve winds the other
        // way about the axis over the same pitch, height and radius. Reversing
        // the axis direction instead would flip the climb as well and land the
        // helix on the other side of the origin.
        setup_code: "\
gp_Ax3 ax3(gp_Pnt(px, py, pz), gp_Dir(dx, dy, dz));
Handle(Geom_CylindricalSurface) cylinder = new Geom_CylindricalSurface(ax3, radius);

// A helix on a cylindrical surface is a 2D line: u = t, v = pitch/(2*pi) * t
double slope = pitch / (2.0 * M_PI);
double nTurns = height / pitch;
// gp_Dir2d normalizes (+/-1, slope) to unit length, so advancing the edge
// parameter by t moves only t / sqrt(1 + slope^2) along u (the angle). Scale
// the parameter range by that length so the edge actually sweeps nTurns full
// turns and the full height instead of falling short.
double dirLen = std::sqrt(1.0 + slope * slope);
double uMax = nTurns * 2.0 * M_PI * dirLen;

Handle(Geom2d_Line) line2d =
    new Geom2d_Line(gp_Pnt2d(0, 0), gp_Dir2d(leftHanded ? -1.0 : 1.0, slope));

BRepBuilderAPI_MakeEdge edgeMaker(line2d, cylinder, 0.0, uMax);
if (!edgeMaker.IsDone()) {
    throw std::runtime_error(\"makeHelixWireHanded: edge construction failed\");
}
BRepBuilderAPI_MakeWire wireMaker(edgeMaker.Edge());
if (!wireMaker.IsDone()) {
    throw std::runtime_error(\"makeHelixWireHanded: wire construction failed\");
}
TopoDS_Shape wire = wireMaker.Shape();
if (!BRepLib::BuildCurves3d(wire, 1.0e-6, GeomAbs_C1, 14, 2000)) {
    throw std::runtime_error(\"makeHelixWireHanded: 3D curve approximation failed\");
}
return store(wire);",
        includes: &[
            "gp_Ax3.hxx", "gp_Pnt.hxx", "gp_Dir.hxx",
            "Geom_CylindricalSurface.hxx", "Geom2d_Line.hxx",
            "gp_Pnt2d.hxx", "gp_Dir2d.hxx",
            "BRepBuilderAPI_MakeEdge.hxx", "BRepBuilderAPI_MakeWire.hxx",
            "BRepLib.hxx", "GeomAbs_Shape.hxx", "TopoDS_Shape.hxx",
        ],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "threadGroove",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::Double("px"), FacadeParam::Double("py"), FacadeParam::Double("pz"),
            FacadeParam::Double("dx"), FacadeParam::Double("dy"), FacadeParam::Double("dz"),
            FacadeParam::Double("pitch"), FacadeParam::Double("length"),
            FacadeParam::Double("coverRadius"), FacadeParam::Double("rootRadius"),
            FacadeParam::Double("coverHalfWidth"), FacadeParam::Double("rootHalfWidth"),
            FacadeParam::Double("phase"),
        ],
        occt_class: "",
        ctor_args: "",
        // The solid a right-handed thread removes from a cylinder of coverRadius
        // about the axis, built from known curves (see facade/src/thread_groove.cpp).
        setup_code: "\
for (double value : {px, py, pz, dx, dy, dz}) {
    if (!std::isfinite(value)) throw std::runtime_error(\"threadGroove: every value must be finite\");
}
// gp_Dir's own zero-length check is compiled out of OCCT release builds.
if (gp_Vec(dx, dy, dz).Magnitude() <= gp::Resolution()) {
    throw std::runtime_error(\"threadGroove: the axis is zero\");
}
gp_Ax3 frame(gp_Pnt(px, py, pz), gp_Dir(dx, dy, dz));
occtwasm::ThreadGrooveSpec spec{pitch, length, coverRadius, rootRadius, coverHalfWidth, rootHalfWidth, phase};
return store(occtwasm::buildThreadGroove(frame, spec));",
        includes: &["gp.hxx", "gp_Ax3.hxx", "gp_Pnt.hxx", "gp_Dir.hxx", "gp_Vec.hxx", "thread_groove.h", "cmath"],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "threadGrooveWithTolerance",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::Double("px"), FacadeParam::Double("py"), FacadeParam::Double("pz"),
            FacadeParam::Double("dx"), FacadeParam::Double("dy"), FacadeParam::Double("dz"),
            FacadeParam::Double("pitch"), FacadeParam::Double("length"),
            FacadeParam::Double("coverRadius"), FacadeParam::Double("rootRadius"),
            FacadeParam::Double("coverHalfWidth"), FacadeParam::Double("rootHalfWidth"),
            FacadeParam::Double("phase"), FacadeParam::Double("tolerance"),
        ],
        occt_class: "",
        ctor_args: "",
        // threadGroove within a tolerance: its helices take as few spans as keep
        // them within a tenth of it, and its edges and vertices carry it. A
        // non-positive tolerance builds what threadGroove builds. threadGroove
        // stays as it is: its Embind arity is load-bearing for callers that bind
        // the raw kernel rather than the TS wrapper.
        setup_code: "\
for (double value : {px, py, pz, dx, dy, dz}) {
    if (!std::isfinite(value)) throw std::runtime_error(\"threadGroove: every value must be finite\");
}
// gp_Dir's own zero-length check is compiled out of OCCT release builds.
if (gp_Vec(dx, dy, dz).Magnitude() <= gp::Resolution()) {
    throw std::runtime_error(\"threadGroove: the axis is zero\");
}
gp_Ax3 frame(gp_Pnt(px, py, pz), gp_Dir(dx, dy, dz));
occtwasm::ThreadGrooveSpec spec{pitch, length, coverRadius, rootRadius, coverHalfWidth, rootHalfWidth, phase, tolerance};
return store(occtwasm::buildThreadGroove(frame, spec));",
        includes: &["gp.hxx", "gp_Ax3.hxx", "gp_Pnt.hxx", "gp_Dir.hxx", "gp_Vec.hxx", "thread_groove.h", "cmath"],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeNonPlanarFace",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("wireId")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepOffsetAPI_MakeFilling filler;
for (TopExp_Explorer ex(get(wireId), TopAbs_EDGE); ex.More(); ex.Next()) {
    filler.Add(TopoDS::Edge(ex.Current()), GeomAbs_C0);
}
filler.Build();
if (!filler.IsDone()) {
    throw std::runtime_error(\"makeNonPlanarFace: construction failed\");
}
return store(filler.Shape());",
        includes: &[
            "BRepOffsetAPI_MakeFilling.hxx", "TopExp_Explorer.hxx",
            "TopoDS.hxx", "GeomAbs_Shape.hxx",
        ],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    // N-sided filling (BRepOffsetAPI_MakeFilling). The boundary is the free
    // edges (position only) plus the supported edges, each meeting its support
    // face with tangent (1) or curvature (2) continuity. Guide edges and points
    // constrain the interior. `params` is empty for OCCT's defaults or exactly
    // [degree, nbPtsOnCur, nbIter, anisotropy, tol2d, tol3d, tolAng, tolCurv,
    // maxDeg, maxSegments]; packing them keeps the WASI signature within
    // wasmtime's 16-scalar limit.
    MethodSpec {
        name: "fillSurface",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::VectorShapeIds("freeEdgeIds"),
            FacadeParam::VectorShapeIds("supportedEdgeIds"),
            FacadeParam::VectorShapeIds("supportFaceIds"),
            FacadeParam::VectorInt("supportOrders"),
            FacadeParam::VectorShapeIds("guideEdgeIds"),
            FacadeParam::VectorDouble("flatPoints"),
            FacadeParam::Uint32("initFaceId"),
            FacadeParam::VectorDouble("params"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (freeEdgeIds.empty() && supportedEdgeIds.empty()) {
    throw std::runtime_error(\"fillSurface: no boundary edges\");
}
if (supportFaceIds.size() != supportedEdgeIds.size()
    || supportOrders.size() != supportedEdgeIds.size()) {
    throw std::runtime_error(\"fillSurface: each supported edge needs one support face and one order\");
}
if (flatPoints.size() % 3 != 0) {
    throw std::runtime_error(\"fillSurface: point coordinates are not a multiple of 3\");
}
if (!params.empty() && params.size() != 10) {
    throw std::runtime_error(\"fillSurface: params must be empty or hold 10 values\");
}
const bool given = !params.empty();
// Casting NaN or a value outside int is undefined, and raw callers can pass anything.
for (const size_t count : {0, 1, 2, 8, 9}) {
    if (given && !(params[count] >= -2147483648.0 && params[count] <= 2147483647.0)) {
        throw std::runtime_error(\"fillSurface: degree, point, iteration and segment counts must be finite integers\");
    }
}
requireFinite(\"fillSurface\", \"flatPoints\", flatPoints);
requireFinite(\"fillSurface\", \"params\", params);
const int degree = given ? static_cast<int>(params[0]) : 3;
const int nbPtsOnCur = given ? static_cast<int>(params[1]) : 15;
const int nbIter = given ? static_cast<int>(params[2]) : 2;
const bool anisotropy = given && params[3] != 0.0;
const double tol2d = given ? params[4] : 0.00001;
const double tol3d = given ? params[5] : 0.0001;
const double tolAng = given ? params[6] : 0.01;
const double tolCurv = given ? params[7] : 0.1;
const int maxDeg = given ? static_cast<int>(params[8]) : 8;
const int maxSegments = given ? static_cast<int>(params[9]) : 9;
if (degree < 1 || nbPtsOnCur < 1 || nbIter < 1 || maxDeg < 1 || maxSegments < 1) {
    throw std::runtime_error(\"fillSurface: degree, point, iteration and segment counts must be positive\");
}
// OCCT's approximation fails with an error from about 36 on, and from somewhere past ten
// million it overruns a buffer instead and corrupts memory.
if (maxDeg > 1000) {
    throw std::runtime_error(\"fillSurface: maxDegree must be at most 1000\");
}
BRepOffsetAPI_MakeFilling filler(degree, nbPtsOnCur, nbIter, anisotropy,
                                 tol2d, tol3d, tolAng, tolCurv, maxDeg, maxSegments);
if (initFaceId != 0) {
    // TopoDS::Face lets a null shape or another type through in a Release build.
    if (get(initFaceId).IsNull() || get(initFaceId).ShapeType() != TopAbs_FACE) {
        throw std::runtime_error(\"fillSurface: initSurface must be a face\");
    }
    filler.LoadInitSurface(TopoDS::Face(get(initFaceId)));
}
for (uint32_t id : freeEdgeIds) {
    filler.Add(TopoDS::Edge(get(id)), GeomAbs_C0);
}
for (size_t i = 0; i < supportedEdgeIds.size(); i++) {
    GeomAbs_Shape order;
    switch (supportOrders[i]) {
        case 1: order = GeomAbs_G1; break;
        // BRepFill_Filling reads the enum as a number of derivatives, where 2 is
        // curvature. That is GeomAbs_C1; GeomAbs_G2 is 3, and it refuses it.
        case 2: order = GeomAbs_C1; break;
        default:
            throw std::runtime_error(\"fillSurface: support order must be 1 (tangent) or 2 (curvature)\");
    }
    filler.Add(TopoDS::Edge(get(supportedEdgeIds[i])), TopoDS::Face(get(supportFaceIds[i])), order);
}
for (uint32_t id : guideEdgeIds) {
    filler.Add(TopoDS::Edge(get(id)), GeomAbs_C0, false);
}
for (size_t i = 0; i < flatPoints.size(); i += 3) {
    filler.Add(gp_Pnt(flatPoints[i], flatPoints[i + 1], flatPoints[i + 2]));
}
filler.Build();
if (!filler.IsDone()) {
    throw std::runtime_error(\"fillSurface: construction failed\");
}
return store(filler.Shape());",
        includes: &[
            "BRepOffsetAPI_MakeFilling.hxx", "TopoDS.hxx", "GeomAbs_Shape.hxx", "gp_Pnt.hxx",
        ],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    // An edge lying on a face's surface through the given points: the points
    // are approximated by a 3D B-spline within `tolerance`, projected onto the
    // surface as a parametric curve (seams and periodic surfaces handled by
    // ProjLib), and the edge is built from that curve. `closed` joins the last
    // point back to the first.
    MethodSpec {
        name: "edgeOnSurface",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("faceId"),
            FacadeParam::VectorDouble("flatPoints"),
            FacadeParam::Double("tolerance"),
            FacadeParam::Bool("closed"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (flatPoints.size() % 3 != 0) {
    throw std::runtime_error(\"edgeOnSurface: point coordinates are not a multiple of 3\");
}
const int n = static_cast<int>(flatPoints.size() / 3);
if (n < 2) {
    throw std::runtime_error(\"edgeOnSurface: need at least 2 points\");
}
if (!(tolerance > 0.0)) {
    throw std::runtime_error(\"edgeOnSurface: tolerance must be positive\");
}
const int count = closed ? n + 1 : n;
NCollection_Array1<gp_Pnt> pts(1, count);
for (int i = 0; i < n; i++) {
    pts.SetValue(i + 1, gp_Pnt(flatPoints[3 * i], flatPoints[3 * i + 1], flatPoints[3 * i + 2]));
}
if (closed) {
    pts.SetValue(count, pts.Value(1));
}
GeomAPI_PointsToBSpline approx(pts, 3, 8, GeomAbs_C2, tolerance);
if (!approx.IsDone()) {
    throw std::runtime_error(\"edgeOnSurface: curve approximation failed\");
}
Handle(Geom_BSplineCurve) curve = approx.Curve();
Handle(Geom_Surface) surface = BRep_Tool::Surface(TopoDS::Face(get(faceId)));
double reached = tolerance;
Handle(Geom2d_Curve) uv = GeomProjLib::Curve2d(
    curve, curve->FirstParameter(), curve->LastParameter(), surface, reached);
if (uv.IsNull()) {
    throw std::runtime_error(\"edgeOnSurface: projection onto the surface failed\");
}
BRepBuilderAPI_MakeEdge maker(uv, surface);
if (!maker.IsDone()) {
    throw std::runtime_error(\"edgeOnSurface: edge construction failed\");
}
TopoDS_Edge edge = maker.Edge();
// The parametric curve is exactly on the surface; only the 3D curve built
// from it approximates, so that tolerance is fixed tight.
if (!BRepLib::BuildCurves3d(edge, 1.0e-7, GeomAbs_C1, 14, 2000)) {
    throw std::runtime_error(\"edgeOnSurface: building the 3D curve failed\");
}
return store(edge);",
        includes: &[
            "NCollection_Array1.hxx", "gp_Pnt.hxx", "GeomAPI_PointsToBSpline.hxx",
            "Geom_BSplineCurve.hxx", "Geom_Surface.hxx", "Geom2d_Curve.hxx",
            "GeomProjLib.hxx", "BRep_Tool.hxx", "BRepBuilderAPI_MakeEdge.hxx",
            "BRepLib.hxx", "TopoDS.hxx", "GeomAbs_Shape.hxx",
        ],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    // An edge lying on `face`'s surface through (u, v) points in the surface's
    // parameter plane, interpolated by a 2D B-spline through the parameters
    // (periodic joins the last point to the first). The 3D curve is built from
    // the pcurve so the edge carries it on the face.
    MethodSpec {
        name: "interpolateUVCurveOnSurface",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("faceId"),
            FacadeParam::VectorDouble("uvFlat"),
            FacadeParam::VectorDouble("paramsFlat"),
            FacadeParam::Bool("periodic"),
            FacadeParam::Double("tolerance"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const TopoDS_Shape& sFace = get(faceId);
if (sFace.IsNull() || sFace.ShapeType() != TopAbs_FACE)
    throw Standard_DomainError(\"expected face\");
TopoDS_Face face = TopoDS::Face(sFace);
if (uvFlat.size() < 4 || uvFlat.size() % 2 != 0)
    throw Standard_ConstructionError(\"uvFlat must be n>=2 pairs\");
const size_t n = uvFlat.size() / 2;
if (n > 1000000 || paramsFlat.size() > 1000001)
    throw Standard_DomainError(\"too many points (max 1000000)\");
if (periodic ? (n < 3 || paramsFlat.size() != n + 1) : (paramsFlat.size() != n))
    throw Standard_ConstructionError(\"params length mismatch or periodic n < 3\");
if (!(tolerance > 0.0))
    throw Standard_ConstructionError(\"tolerance must be positive\");
// Without the location argument, OCCT gives a moved copy of the surface, and a pcurve on a copy is not on the face.
TopLoc_Location loc;
Handle(Geom_Surface) surf = BRep_Tool::Surface(face, loc);
if (surf.IsNull())
    throw Standard_ConstructionError(\"face has no surface\");
Handle(NCollection_HArray1<gp_Pnt2d>) pts = new NCollection_HArray1<gp_Pnt2d>(1, static_cast<int>(n));
for (size_t k = 0; k < n; ++k)
    pts->SetValue(static_cast<int>(k) + 1, gp_Pnt2d(uvFlat[2*k], uvFlat[2*k+1]));
// Geom2dAPI_Interpolate refuses close points without a reason, and never compares the last point with the first.
for (size_t k = 0; k + (periodic ? 0 : 1) < n; ++k) {
    const size_t next = (k + 1) % n;
    if (pts->Value(static_cast<int>(k) + 1).Distance(pts->Value(static_cast<int>(next) + 1)) < tolerance)
        throw std::runtime_error(\"interpolateUVCurveOnSurface: points \" + std::to_string(k) + \" and \" +
                                 std::to_string(next) + \" are closer than the tolerance\");
}
Handle(NCollection_HArray1<Standard_Real>) par = new NCollection_HArray1<Standard_Real>(1, static_cast<int>(paramsFlat.size()));
for (size_t k = 0; k < paramsFlat.size(); ++k)
    par->SetValue(static_cast<int>(k) + 1, paramsFlat[k]);
Geom2dAPI_Interpolate interp(pts, par, periodic, tolerance);
interp.Perform();
if (!interp.IsDone())
    throw Standard_ConstructionError(\"Geom2dAPI_Interpolate failed\");
Handle(Geom2d_Curve) curve = interp.Curve();
if (curve.IsNull())
    throw Standard_ConstructionError(\"interpolate returned null curve\");
BRepBuilderAPI_MakeEdge mk(curve, surf);
if (!mk.IsDone())
    throw Standard_ConstructionError(\"MakeEdge failed\");
TopoDS_Edge edge = mk.Edge();
if (!BRepLib::BuildCurves3d(edge, 1e-7, GeomAbs_C1, 14, 2000))
    throw Standard_ConstructionError(\"BuildCurves3d failed\");
edge.Move(loc);
return store(edge);",
        includes: &[
            "BRep_Tool.hxx", "BRepBuilderAPI_MakeEdge.hxx", "BRepLib.hxx", "Geom_Surface.hxx",
            "Geom2d_Curve.hxx", "Geom2d_BSplineCurve.hxx", "Geom2dAPI_Interpolate.hxx",
            "NCollection_HArray1.hxx", "gp_Pnt2d.hxx", "TopAbs.hxx", "TopLoc_Location.hxx",
            "TopoDS.hxx", "TopoDS_Shape.hxx", "TopoDS_Edge.hxx", "TopoDS_Face.hxx", "GeomAbs_Shape.hxx",
            "Standard_ConstructionError.hxx", "Standard_DomainError.hxx", "Standard_Failure.hxx",
            "stdexcept", "string", "vector",
        ],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "addHolesInFace",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("faceId"),
            FacadeParam::VectorShapeIds("holeWireIds"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
TopoDS_Face face = TopoDS::Face(get(faceId));
BRepBuilderAPI_MakeFace maker(face);
for (uint32_t wid : holeWireIds) {
    maker.Add(TopoDS::Wire(get(wid)));
}
if (!maker.IsDone()) {
    throw std::runtime_error(\"addHolesInFace: construction failed\");
}
// Add holes as-is, then let ShapeFix_Face classify the outer boundary by
// area and orient each inner wire opposite to it. The old unconditional
// hole.Reverse() produced a mis-oriented (invalid) face whenever a hole did
// not arrive same-wound as the outer -- exactly the case for font glyph
// counters (8, O, A) -- leaving the extruded solid invalid so a fuse/cut
// (e.g. embossed text) failed.
ShapeFix_Face fixer(TopoDS::Face(maker.Shape()));
fixer.FixOrientation();
fixer.Perform();
return store(fixer.Face());",
        includes: &["BRepBuilderAPI_MakeFace.hxx", "TopoDS.hxx", "TopoDS_Wire.hxx", "ShapeFix_Face.hxx"],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "removeHolesFromFace",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("faceId"),
            FacadeParam::VectorInt("holeIndices"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
TopoDS_Face face = TopoDS::Face(get(faceId));
// Collect inner wires (all wires except the outer wire)
TopoDS_Wire outer = ShapeAnalysis::OuterWire(face);
std::vector<TopoDS_Wire> innerWires;
for (TopExp_Explorer ex(face, TopAbs_WIRE); ex.More(); ex.Next()) {
    TopoDS_Wire w = TopoDS::Wire(ex.Current());
    if (!w.IsSame(outer)) {
        innerWires.push_back(w);
    }
}
// Build set of indices to remove
std::set<int> removeSet(holeIndices.begin(), holeIndices.end());
// Rebuild face: start from outer wire on the same surface
Handle(Geom_Surface) geomSurf = BRep_Tool::Surface(face);
BRepBuilderAPI_MakeFace maker(geomSurf, outer, true);
for (int i = 0; i < static_cast<int>(innerWires.size()); i++) {
    if (removeSet.find(i) == removeSet.end()) {
        maker.Add(innerWires[i]);
    }
}
if (!maker.IsDone()) {
    throw std::runtime_error(\"removeHolesFromFace: construction failed\");
}
return store(maker.Shape());",
        includes: &[
            "BRepBuilderAPI_MakeFace.hxx", "BRep_Tool.hxx", "Geom_Surface.hxx",
            "ShapeAnalysis.hxx", "TopExp_Explorer.hxx", "TopoDS.hxx", "TopoDS_Wire.hxx",
        ],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "solidFromShell",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("shellId")],
        occt_class: "",
        ctor_args: "",
        setup_code: "return makeSolid(shellId);",
        includes: &[],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "buildSolidFromFaces",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::VectorShapeIds("faceIds"),
            FacadeParam::Double("tolerance"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "return sewAndSolidify(faceIds, tolerance);",
        includes: &[],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "sewAndSolidify",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::VectorShapeIds("faceIds"),
            FacadeParam::Double("tolerance"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepBuilderAPI_Sewing sewer(tolerance);
for (uint32_t fid : faceIds) {
    sewer.Add(get(fid));
}
sewer.Perform();
TopoDS_Shape sewn = sewer.SewedShape();
// A null sewn shape would trap on ShapeType() below (a null handle deref is a
// hard WASM trap, not a catchable Standard_Failure), so reject it up front.
if (sewn.IsNull()) {
    throw std::runtime_error(\"sewAndSolidify: sewing produced no shape\");
}
// Try to make a solid from the sewn shell
if (sewn.ShapeType() == TopAbs_SHELL) {
    BRepBuilderAPI_MakeSolid maker(TopoDS::Shell(sewn));
    if (maker.IsDone()) {
        return store(maker.Shape());
    }
}
return store(sewn);",
        includes: &["BRepBuilderAPI_Sewing.hxx", "BRepBuilderAPI_MakeSolid.hxx", "TopoDS.hxx"],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "buildTriFace",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::Double("ax"), FacadeParam::Double("ay"), FacadeParam::Double("az"),
            FacadeParam::Double("bx"), FacadeParam::Double("by"), FacadeParam::Double("bz"),
            FacadeParam::Double("cx2"), FacadeParam::Double("cy2"), FacadeParam::Double("cz2"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
gp_Pnt pa(ax, ay, az), pb(bx, by, bz), pc(cx2, cy2, cz2);
BRepBuilderAPI_MakeWire wireMaker;
wireMaker.Add(BRepBuilderAPI_MakeEdge(pa, pb).Edge());
wireMaker.Add(BRepBuilderAPI_MakeEdge(pb, pc).Edge());
wireMaker.Add(BRepBuilderAPI_MakeEdge(pc, pa).Edge());
if (!wireMaker.IsDone()) {
    throw std::runtime_error(\"buildTriFace: wire construction failed\");
}
BRepBuilderAPI_MakeFace faceMaker(wireMaker.Wire());
if (!faceMaker.IsDone()) {
    throw std::runtime_error(\"buildTriFace: face construction failed\");
}
return store(faceMaker.Shape());",
        includes: &[
            "BRepBuilderAPI_MakeEdge.hxx", "BRepBuilderAPI_MakeFace.hxx",
            "BRepBuilderAPI_MakeWire.hxx", "gp_Pnt.hxx",
        ],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "makeTangentArc",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::Double("x1"), FacadeParam::Double("y1"), FacadeParam::Double("z1"),
            FacadeParam::Double("tx"), FacadeParam::Double("ty"), FacadeParam::Double("tz"),
            FacadeParam::Double("x2"), FacadeParam::Double("y2"), FacadeParam::Double("z2"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
gp_Pnt startPt(x1, y1, z1);
gp_Vec tangent(tx, ty, tz);
gp_Pnt endPt(x2, y2, z2);

GC_MakeArcOfCircle arcMaker(startPt, tangent, endPt);
if (!arcMaker.IsDone()) {
    throw std::runtime_error(\"makeTangentArc: arc construction failed\");
}

BRepBuilderAPI_MakeEdge edgeMaker(arcMaker.Value());
if (!edgeMaker.IsDone()) {
    throw std::runtime_error(\"makeTangentArc: edge construction failed\");
}
return store(edgeMaker.Shape());",
        includes: &["GC_MakeArcOfCircle.hxx", "BRepBuilderAPI_MakeEdge.hxx", "gp_Pnt.hxx", "gp_Vec.hxx"],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "bsplineSurface",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::VectorDouble("flatPoints"),
            FacadeParam::Int("rows"),
            FacadeParam::Int("cols"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (rows < 2 || cols < 2) {
    throw std::runtime_error(\"bsplineSurface: need at least 2x2 grid\");
}
int nPts = static_cast<int>(flatPoints.size()) / 3;
if (nPts != rows * cols) {
    throw std::runtime_error(\"bsplineSurface: point count mismatch\");
}

// Build a 2D array of gp_Pnt (1-based indexing)
NCollection_Array2<gp_Pnt> points(1, rows, 1, cols);
for (int r = 0; r < rows; r++) {
    for (int c = 0; c < cols; c++) {
        int idx = (r * cols + c) * 3;
        points.SetValue(r + 1, c + 1,
                        gp_Pnt(flatPoints[idx], flatPoints[idx + 1], flatPoints[idx + 2]));
    }
}

GeomAPI_PointsToBSplineSurface approx(points, 3, 8, GeomAbs_C2, 1e-3);
if (!approx.IsDone()) {
    throw std::runtime_error(\"bsplineSurface: approximation failed\");
}

BRepBuilderAPI_MakeFace faceMaker(approx.Surface(), 1e-3);
if (!faceMaker.IsDone()) {
    throw std::runtime_error(\"bsplineSurface: face construction failed\");
}
return store(faceMaker.Shape());",
        includes: &[
            "NCollection_Array2.hxx", "gp_Pnt.hxx",
            "GeomAPI_PointsToBSplineSurface.hxx", "GeomAbs_Shape.hxx",
            "Geom_BSplineSurface.hxx", "BRepBuilderAPI_MakeFace.hxx",
        ],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    // A B-spline surface, rational when `weights` is given, built from its
    // poles and knots as a face over the whole surface. `flatPoles` holds
    // nbPolesU rows of nbPolesV xyz poles (u outer, as Geom_BSplineSurface
    // indexes them); `weights` is empty or one per pole in the same order;
    // `layout` is [degreeU, degreeV, nbPolesU, nbPolesV, periodicU, periodicV],
    // packed to keep the WASI signature within wasmtime's 16-scalar limit.
    // The constructor's own checks are restated here so each rejection says
    // which value is wrong.
    MethodSpec {
        name: "nurbsSurface",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::VectorDouble("flatPoles"),
            FacadeParam::VectorDouble("weights"),
            FacadeParam::VectorDouble("knotsU"),
            FacadeParam::VectorDouble("knotsV"),
            FacadeParam::VectorInt("multsU"),
            FacadeParam::VectorInt("multsV"),
            FacadeParam::VectorInt("layout"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (layout.size() != 6) {
    throw std::runtime_error(\"nurbsSurface: layout must be [degreeU, degreeV, nbPolesU, nbPolesV, periodicU, periodicV]\");
}
const int degreeU = layout[0];
const int degreeV = layout[1];
const int nbU = layout[2];
const int nbV = layout[3];
const bool periodicU = layout[4] != 0;
const bool periodicV = layout[5] != 0;
const int maxDegree = Geom_BSplineSurface::MaxDegree();
if (degreeU < 1 || degreeV < 1 || degreeU > maxDegree || degreeV > maxDegree) {
    throw std::runtime_error(\"nurbsSurface: degrees must be from 1 to \" + std::to_string(maxDegree));
}
if (nbU < 2 || nbV < 2) {
    throw std::runtime_error(\"nurbsSurface: needs at least 2 poles in each direction\");
}
const size_t count = static_cast<size_t>(nbU) * static_cast<size_t>(nbV);
if (flatPoles.size() != 3 * count) {
    throw std::runtime_error(\"nurbsSurface: expected \" + std::to_string(3 * count)
                             + \" pole coordinates for \" + std::to_string(nbU) + \" x \"
                             + std::to_string(nbV) + \" poles, got \" + std::to_string(flatPoles.size()));
}
for (double c : flatPoles) {
    if (!std::isfinite(c)) {
        throw std::runtime_error(\"nurbsSurface: pole coordinates must be finite\");
    }
}
if (!weights.empty() && weights.size() != count) {
    throw std::runtime_error(\"nurbsSurface: weights must be empty or one per pole\");
}
for (double w : weights) {
    if (!(w > gp::Resolution()) || !std::isfinite(w)) {
        throw std::runtime_error(\"nurbsSurface: weights must be positive and finite\");
    }
}
// Poles each knot vector implies (BSplCLib::NbPoles), or 0 when the
// multiplicities are out of range.
auto polesFor = [](const std::vector<double>& knots, const std::vector<int>& mults,
                   int degree, bool periodic, const char* dir) -> int {
    if (knots.size() < 2 || knots.size() != mults.size()) {
        throw std::runtime_error(std::string(\"nurbsSurface: \") + dir
                                 + \" needs two or more knots, each with a multiplicity\");
    }
    for (double k : knots) {
        if (!std::isfinite(k)) {
            throw std::runtime_error(std::string(\"nurbsSurface: \") + dir + \" knots must be finite\");
        }
    }
    for (size_t i = 1; i < knots.size(); i++) {
        if (!(knots[i] - knots[i - 1] > Epsilon(std::abs(knots[i - 1])))) {
            throw std::runtime_error(std::string(\"nurbsSurface: \") + dir + \" knots must increase\");
        }
    }
    const int first = mults.front();
    const int last = mults.back();
    int sigma = 0;
    if (periodic) {
        if (first < 1 || first > degree || first != last) {
            return 0;
        }
        sigma = first;
    } else {
        if (first < 1 || last < 1 || first > degree + 1 || last > degree + 1) {
            return 0;
        }
        sigma = first + last - degree - 1;
    }
    for (size_t i = 1; i + 1 < mults.size(); i++) {
        if (mults[i] < 1 || mults[i] > degree) {
            return 0;
        }
        sigma += mults[i];
    }
    return sigma;
};
if (polesFor(knotsU, multsU, degreeU, periodicU, \"u\") != nbU) {
    throw std::runtime_error(\"nurbsSurface: u knots and multiplicities do not fit \"
                             + std::to_string(nbU) + \" poles of degree \" + std::to_string(degreeU));
}
if (polesFor(knotsV, multsV, degreeV, periodicV, \"v\") != nbV) {
    throw std::runtime_error(\"nurbsSurface: v knots and multiplicities do not fit \"
                             + std::to_string(nbV) + \" poles of degree \" + std::to_string(degreeV));
}

NCollection_Array2<gp_Pnt> poles(1, nbU, 1, nbV);
NCollection_Array2<double> weightGrid(1, nbU, 1, nbV);
for (int i = 0; i < nbU; i++) {
    for (int j = 0; j < nbV; j++) {
        const size_t k = static_cast<size_t>(i) * nbV + j;
        poles.SetValue(i + 1, j + 1, gp_Pnt(flatPoles[3 * k], flatPoles[3 * k + 1], flatPoles[3 * k + 2]));
        weightGrid.SetValue(i + 1, j + 1, weights.empty() ? 1.0 : weights[k]);
    }
}
NCollection_Array1<double> uKnots(1, static_cast<int>(knotsU.size()));
NCollection_Array1<int> uMults(1, static_cast<int>(multsU.size()));
for (size_t i = 0; i < knotsU.size(); i++) {
    uKnots.SetValue(static_cast<int>(i) + 1, knotsU[i]);
    uMults.SetValue(static_cast<int>(i) + 1, multsU[i]);
}
NCollection_Array1<double> vKnots(1, static_cast<int>(knotsV.size()));
NCollection_Array1<int> vMults(1, static_cast<int>(multsV.size()));
for (size_t i = 0; i < knotsV.size(); i++) {
    vKnots.SetValue(static_cast<int>(i) + 1, knotsV[i]);
    vMults.SetValue(static_cast<int>(i) + 1, multsV[i]);
}

Handle(Geom_BSplineSurface) surface = weights.empty()
    ? new Geom_BSplineSurface(poles, uKnots, vKnots, uMults, vMults, degreeU, degreeV,
                              periodicU, periodicV)
    : new Geom_BSplineSurface(poles, weightGrid, uKnots, vKnots, uMults, vMults, degreeU,
                              degreeV, periodicU, periodicV);
BRepBuilderAPI_MakeFace faceMaker(surface, Precision::Confusion());
if (!faceMaker.IsDone()) {
    throw std::runtime_error(\"nurbsSurface: face construction failed\");
}
return store(faceMaker.Shape());",
        includes: &[
            "NCollection_Array1.hxx", "NCollection_Array2.hxx", "gp.hxx", "gp_Pnt.hxx",
            "Geom_BSplineSurface.hxx", "BRepBuilderAPI_MakeFace.hxx", "Precision.hxx",
            "Standard_Real.hxx", "cmath",
        ],
        category: "construction",
        return_type: ReturnType::ShapeId,
    },
    // ── Topology ────────────────────────────────────────────────
    MethodSpec {
        name: "getShapeType",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
switch (get(id).ShapeType()) {
case TopAbs_VERTEX: return \"vertex\";
case TopAbs_EDGE: return \"edge\";
case TopAbs_WIRE: return \"wire\";
case TopAbs_FACE: return \"face\";
case TopAbs_SHELL: return \"shell\";
case TopAbs_SOLID: return \"solid\";
case TopAbs_COMPSOLID: return \"compsolid\";
case TopAbs_COMPOUND: return \"compound\";
default: return \"shape\";
}",
        includes: &["TopAbs_ShapeEnum.hxx"],
        category: "topology",
        return_type: ReturnType::String,
    },
    MethodSpec {
        name: "getSubShapes",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id"), FacadeParam::String("shapeType")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
TopologyIndex scratch(get(id));
const TopologyIndex::Map& map = topologyFor(id, scratch).of(parseShapeType(shapeType));
BatchScope result(*this, static_cast<size_t>(map.Extent()));
for (int i = 1; i <= map.Extent(); i++) {
    result.add(map.FindKey(i));
}
return result.take();",
        includes: &[
            "TopAbs_ShapeEnum.hxx", "TopExp.hxx",
            "NCollection_IndexedMap.hxx", "TopTools_ShapeMapHasher.hxx",
        ],
        category: "topology",
        return_type: ReturnType::VectorShapeIds,
    },
    MethodSpec {
        name: "subShapeCount",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id"), FacadeParam::String("shapeType")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
TopologyIndex scratch(get(id));
return topologyFor(id, scratch).count(parseShapeType(shapeType));",
        includes: &[
            "TopAbs_ShapeEnum.hxx", "TopExp.hxx",
            "NCollection_IndexedMap.hxx", "TopTools_ShapeMapHasher.hxx",
        ],
        category: "topology",
        return_type: ReturnType::Int,
    },
    MethodSpec {
        name: "subShapeHashes",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("id"),
            FacadeParam::String("shapeType"),
            FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        // Deduplicated sub-shape hashes with no per-sub-shape arena handle,
        // mirroring edgeToFaceMap's handle-free hash reporting (see issue #206).
        setup_code: "\
requireHashUpperBound(hashUpperBound);
TopologyIndex scratch(get(id));
const TopologyIndex::Map& map = topologyFor(id, scratch).of(parseShapeType(shapeType));
std::vector<int> result;
result.reserve(map.Extent());
for (int i = 1; i <= map.Extent(); i++) {
    result.push_back(static_cast<int>(TopTools_ShapeMapHasher{}(map.FindKey(i)) %
                                      static_cast<size_t>(hashUpperBound)));
}
return result;",
        includes: &[
            "TopAbs_ShapeEnum.hxx", "TopExp.hxx",
            "NCollection_IndexedMap.hxx", "TopTools_ShapeMapHasher.hxx",
        ],
        category: "topology",
        return_type: ReturnType::VectorInt,
    },
    MethodSpec {
        name: "distanceBetween",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("a"), FacadeParam::ShapeId("b")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto nearest = occtwasm::nearestPoints(get(a), get(b));
if (!nearest) {
    throw std::runtime_error(\"distanceBetween: computation failed\");
}
return nearest->distance;",
        includes: &["nearest_points.h"],
        category: "topology",
        return_type: ReturnType::Double,
    },
    MethodSpec {
        name: "closestPoints",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("a"), FacadeParam::ShapeId("b")],
        occt_class: "",
        ctor_args: "",
        // Returns [distance, aX, aY, aZ, bX, bY, bZ].
        setup_code: "\
const auto nearest = occtwasm::nearestPoints(get(a), get(b));
if (!nearest) {
    throw std::runtime_error(\"closestPoints: computation failed\");
}
const auto& [distance, onA, onB] = *nearest;
return {distance, onA.X(), onA.Y(), onA.Z(), onB.X(), onB.Y(), onB.Z()};",
        includes: &["nearest_points.h"],
        category: "topology",
        return_type: ReturnType::VectorDouble,
    },
    MethodSpec {
        name: "isSame",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("a"), FacadeParam::ShapeId("b")],
        occt_class: "",
        ctor_args: "",
        setup_code: "return get(a).IsSame(get(b));",
        includes: &[],
        category: "topology",
        return_type: ReturnType::Bool,
    },
    MethodSpec {
        name: "isEqual",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("a"), FacadeParam::ShapeId("b")],
        occt_class: "",
        ctor_args: "",
        setup_code: "return get(a).IsEqual(get(b));",
        includes: &[],
        category: "topology",
        return_type: ReturnType::Bool,
    },
    MethodSpec {
        name: "isNull",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "return get(id).IsNull();",
        includes: &[],
        category: "topology",
        return_type: ReturnType::Bool,
    },
    MethodSpec {
        name: "hashCode",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id"), FacadeParam::Int("upperBound")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
requireHashUpperBound(upperBound);
return static_cast<int>(TopTools_ShapeMapHasher{}(get(id)) % static_cast<size_t>(upperBound));",
        includes: &["TopTools_ShapeMapHasher.hxx"],
        category: "topology",
        return_type: ReturnType::Int,
    },
    MethodSpec {
        name: "shapeOrientation",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
switch (get(id).Orientation()) {
case TopAbs_FORWARD:
    return \"forward\";
case TopAbs_REVERSED:
    return \"reversed\";
case TopAbs_INTERNAL:
    return \"internal\";
case TopAbs_EXTERNAL:
    return \"external\";
default:
    return \"unknown\";
}",
        includes: &["TopAbs_Orientation.hxx"],
        category: "topology",
        return_type: ReturnType::String,
    },
    MethodSpec {
        name: "iterShapes",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BatchScope result(*this, 0);
for (TopoDS_Iterator it(get(id)); it.More(); it.Next()) {
    result.add(it.Value());
}
return result.take();",
        includes: &["TopoDS_Iterator.hxx"],
        category: "topology",
        return_type: ReturnType::VectorShapeIds,
    },
    // The edges of `wire` in boundary traversal order as seen on `face`: one
    // entry per edge use (a seam edge appears twice), each oriented along the
    // traversal of `wire` (its orientation composed from the wire's). The face's
    // orientation only steers branch traversal, not each entry's orientation.
    MethodSpec {
        name: "wireEdgesOnFace",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("wireId"), FacadeParam::ShapeId("faceId")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const TopoDS_Shape& sWire = get(wireId);
const TopoDS_Shape& sFace = get(faceId);
if (sWire.IsNull() || sWire.ShapeType() != TopAbs_WIRE)
    throw Standard_DomainError(\"wireId is not a wire\");
if (sFace.IsNull() || sFace.ShapeType() != TopAbs_FACE)
    throw Standard_DomainError(\"faceId is not a face\");
TopoDS_Wire w = TopoDS::Wire(sWire);
TopoDS_Face f = TopoDS::Face(sFace);
size_t boundaryUses = 0;
for (TopoDS_Iterator it(w); it.More(); it.Next()) {
    const TopAbs_Orientation side = it.Value().Orientation();
    if (side == TopAbs_FORWARD || side == TopAbs_REVERSED) ++boundaryUses;
}
BatchScope result(*this, boundaryUses);
size_t walked = 0;
for (BRepTools_WireExplorer ex(w, f); ex.More(); ex.Next(), ++walked) result.add(ex.Current());
// The explorer stops without an error where it finds no next edge.
if (walked != boundaryUses)
    throw Standard_DomainError(\"the edges of the wire do not form one chain on the face\");
return result.take();",
        includes: &[
            "BRepTools_WireExplorer.hxx", "TopAbs.hxx", "TopAbs_Orientation.hxx", "TopoDS.hxx",
            "TopoDS_Iterator.hxx", "TopoDS_Shape.hxx", "TopoDS_Wire.hxx", "TopoDS_Face.hxx",
            "TopoDS_Edge.hxx", "Standard_DomainError.hxx",
        ],
        category: "topology",
        return_type: ReturnType::VectorShapeIds,
    },
    MethodSpec {
        name: "edgeToFaceMap",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id"), FacadeParam::Int("hashUpperBound")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
requireHashUpperBound(hashUpperBound);
const auto& shape = get(id);
std::vector<int> result;
auto hashShape = [&](const TopoDS_Shape& s) -> int {
    return static_cast<int>(TopTools_ShapeMapHasher{}(s) %
                            static_cast<size_t>(hashUpperBound));
};
for (TopExp_Explorer exE(shape, TopAbs_EDGE); exE.More(); exE.Next()) {
    int edgeHash = hashShape(exE.Current());
    std::vector<int> faceHashes;
    for (TopExp_Explorer exF(shape, TopAbs_FACE); exF.More(); exF.Next()) {
        for (TopExp_Explorer exFE(exF.Current(), TopAbs_EDGE); exFE.More(); exFE.Next()) {
            if (exFE.Current().IsSame(exE.Current())) {
                faceHashes.push_back(hashShape(exF.Current()));
                break;
            }
        }
    }
    if (!faceHashes.empty()) {
        result.push_back(edgeHash);
        result.push_back(static_cast<int>(faceHashes.size()));
        result.insert(result.end(), faceHashes.begin(), faceHashes.end());
    }
}
return result;",
        includes: &["TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx"],
        category: "topology",
        return_type: ReturnType::VectorInt,
    },
    MethodSpec {
        name: "subShapesIndexed",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("shapeId"),
            FacadeParam::ShapeId("partId"),
            FacadeParam::String("shapeType"),
        ],
        occt_class: "",
        ctor_args: "",
        // `shape` keeps its index for later queries. `part` is read once, so it keeps none.
        setup_code: "\
const TopAbs_ShapeEnum kind = parseShapeType(shapeType);
TopologyIndex scratch(get(partId));
TopologyIndex& whole = keptTopology(shapeId);
const TopologyIndex::Map& subs = topologyFor(partId, scratch).of(kind);
std::vector<int> result;
result.reserve(static_cast<size_t>(subs.Extent()));
for (int i = 1; i <= subs.Extent(); i++) {
    result.push_back(whole.positionOf(subs.FindKey(i)));
}
return result;",
        includes: &["TopAbs_ShapeEnum.hxx"],
        category: "topology",
        return_type: ReturnType::VectorInt,
    },
    MethodSpec {
        name: "ancestorsIndexed",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("id"),
            FacadeParam::String("subType"),
            FacadeParam::String("ancestorType"),
        ],
        occt_class: "",
        ctor_args: "",
        // Packed as [n, n + 1 offsets, values]. The TS wrapper and the crate split it.
        setup_code: "\
const TopAbs_ShapeEnum sub = parseShapeType(subType);
const TopAbs_ShapeEnum ancestor = parseShapeType(ancestorType);
// TopAbs orders kinds from the compound down to the vertex. Checked before
// keptTopology, so a refused query keeps no index.
if (ancestor >= sub) {
    throw std::runtime_error(\"an ancestor's kind must hold the sub-shape's kind\");
}
const TopologyIndex::Ancestors& found = keptTopology(id).ancestors(sub, ancestor);
std::vector<int> result;
result.reserve(1 + found.offsets.size() + found.values.size());
result.push_back(static_cast<int>(found.offsets.size()) - 1);
result.insert(result.end(), found.offsets.begin(), found.offsets.end());
result.insert(result.end(), found.values.begin(), found.values.end());
return result;",
        includes: &["TopAbs_ShapeEnum.hxx"],
        category: "topology",
        return_type: ReturnType::Ancestors,
    },
    MethodSpec {
        name: "downcast",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id"), FacadeParam::String("targetType")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(id);
TopAbs_ShapeEnum target = parseShapeType(targetType);
if (shape.ShapeType() != target) {
    throw std::runtime_error(\"downcast: shape type mismatch\");
}
// The shape is already the requested type, so the cast is a pure identity.
// Return the existing id instead of storing a duplicate handle, sparing
// callers the post-downcast release() bookkeeping (see issue #205).
return id;",
        includes: &["TopAbs_ShapeEnum.hxx", "TopoDS.hxx"],
        category: "topology",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "adjacentFaces",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("shapeId"), FacadeParam::ShapeId("faceId")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(shapeId);
const auto& targetFace = get(faceId);
BatchScope result(*this, 0);

// Find faces that share an edge with targetFace
for (TopExp_Explorer exF(shape, TopAbs_FACE); exF.More(); exF.Next()) {
    if (exF.Current().IsSame(targetFace))
        continue;
    bool adjacent = false;
    for (TopExp_Explorer exE1(targetFace, TopAbs_EDGE); exE1.More() && !adjacent;
         exE1.Next()) {
        for (TopExp_Explorer exE2(exF.Current(), TopAbs_EDGE); exE2.More(); exE2.Next()) {
            if (exE1.Current().IsSame(exE2.Current())) {
                adjacent = true;
                break;
            }
        }
    }
    if (adjacent) {
        result.add(exF.Current());
    }
}
return result.take();",
        includes: &["TopExp_Explorer.hxx"],
        category: "topology",
        return_type: ReturnType::VectorShapeIds,
    },
    MethodSpec {
        name: "sharedEdges",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("faceA"), FacadeParam::ShapeId("faceB")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& fa = get(faceA);
const auto& fb = get(faceB);
BatchScope result(*this, 0);
for (TopExp_Explorer exA(fa, TopAbs_EDGE); exA.More(); exA.Next()) {
    for (TopExp_Explorer exB(fb, TopAbs_EDGE); exB.More(); exB.Next()) {
        if (exA.Current().IsSame(exB.Current())) {
            result.add(exA.Current());
            break;
        }
    }
}
return result.take();",
        includes: &["TopExp_Explorer.hxx"],
        category: "topology",
        return_type: ReturnType::VectorShapeIds,
    },
    // ── Query ──────────────────────────────────────────────────────
    MethodSpec {
        name: "getBoundingBox",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id"), FacadeParam::Bool("useTriangulation")],
        occt_class: "",
        ctor_args: "",
        // Surface-precise bounds independent of tessellation state: OCCT's
        // AddOptimal, with each BSpline/Bezier face's extremes certified against
        // its control net (addPreciseBounds in kernel.cpp). useShapeTolerance is
        // off, matching brepjs's call surface.
        setup_code: "\
const auto& shape = get(id);
Bnd_Box box;
addPreciseBounds(shape, box, useTriangulation);
if (box.IsVoid()) {
    throw std::runtime_error(\"getBoundingBox: shape has no geometry\");
}
BBoxData result{};
box.Get(result.xmin, result.ymin, result.zmin, result.xmax, result.ymax, result.zmax);
return result;",
        includes: &["BRepBndLib.hxx", "Bnd_Box.hxx"],
        category: "query",
        return_type: ReturnType::BBoxData,
    },
    MethodSpec {
        name: "getBoundingBoxLoose",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id"), FacadeParam::Bool("useTriangulation")],
        occt_class: "",
        ctor_args: "",
        // BRepBndLib::Add skips AddOptimal's per-surface extremum search:
        // triangulation nodes when present, otherwise analytic extents or
        // BSpline control hulls, enlarged by the shape tolerance. Always
        // contains the getBoundingBox result.
        setup_code: "\
const auto& shape = get(id);
Bnd_Box box;
BRepBndLib::Add(shape, box, useTriangulation);
if (box.IsVoid()) {
    throw std::runtime_error(\"getBoundingBoxLoose: shape has no geometry\");
}
BBoxData result{};
box.Get(result.xmin, result.ymin, result.zmin, result.xmax, result.ymax, result.zmax);
return result;",
        includes: &["BRepBndLib.hxx", "Bnd_Box.hxx"],
        category: "query",
        return_type: ReturnType::BBoxData,
    },
    MethodSpec {
        name: "getVolume",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(id);
GProp_GProps props;
volumeProperties(shape, props);
return props.Mass();",
        includes: &["BRepGProp.hxx", "GProp_GProps.hxx"],
        category: "query",
        return_type: ReturnType::Double,
    },
    MethodSpec {
        name: "getSurfaceArea",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(id);
GProp_GProps props;
surfaceProperties(shape, props);
return props.Mass();",
        includes: &["BRepGProp.hxx", "GProp_GProps.hxx"],
        category: "query",
        return_type: ReturnType::Double,
    },
    MethodSpec {
        name: "getLength",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(id);
GProp_GProps props;
BRepGProp::LinearProperties(shape, props);
return props.Mass();",
        includes: &["BRepGProp.hxx", "GProp_GProps.hxx"],
        category: "query",
        return_type: ReturnType::Double,
    },
    // The tolerance OCCT stores on a single vertex, edge or face (its own
    // BRep_Tool::Tolerance, not the largest tolerance of its sub-shapes).
    MethodSpec {
        name: "shapeTolerance",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const TopoDS_Shape& s = get(id);
switch (s.ShapeType()) {
case TopAbs_VERTEX:
    return BRep_Tool::Tolerance(TopoDS::Vertex(s));
case TopAbs_EDGE:
    return BRep_Tool::Tolerance(TopoDS::Edge(s));
case TopAbs_FACE:
    return BRep_Tool::Tolerance(TopoDS::Face(s));
default:
    throw Standard_DomainError(\"expected vertex, edge or face\");
}
return 0.0;",
        includes: &[
            "BRep_Tool.hxx", "TopAbs.hxx", "TopoDS.hxx", "TopoDS_Shape.hxx", "TopoDS_Vertex.hxx",
            "TopoDS_Edge.hxx", "TopoDS_Face.hxx", "Standard_DomainError.hxx",
        ],
        category: "query",
        return_type: ReturnType::Double,
    },
    MethodSpec {
        name: "getCenterOfMass",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(id);
GProp_GProps props;
volumeProperties(shape, props);
gp_Pnt com = props.CentreOfMass();
return {com.X(), com.Y(), com.Z()};",
        includes: &["BRepGProp.hxx", "GProp_GProps.hxx", "gp_Pnt.hxx"],
        category: "query",
        return_type: ReturnType::VectorDouble,
    },
    // Whether an edge is flagged degenerated (e.g. the pole edge of a sphere).
    MethodSpec {
        name: "degeneratedShape",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const TopoDS_Shape& s = get(id);
if (s.IsNull() || s.ShapeType() != TopAbs_EDGE) throw Standard_DomainError(\"expected edge\");
return BRep_Tool::Degenerated(TopoDS::Edge(s));",
        includes: &[
            "BRep_Tool.hxx", "TopAbs.hxx", "TopoDS.hxx", "TopoDS_Shape.hxx", "TopoDS_Edge.hxx",
            "Standard_DomainError.hxx",
        ],
        category: "query",
        return_type: ReturnType::Bool,
    },
    MethodSpec {
        name: "getInertia",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        // Row-major 3x3 matrix of inertia about the center of mass (gp_Mat is
        // 1-indexed). Symmetric: result[1]==[3], [2]==[6], [5]==[7].
        setup_code: "\
const auto& shape = get(id);
GProp_GProps props;
volumeProperties(shape, props);
gp_Mat m = props.MatrixOfInertia();
return {m(1, 1), m(1, 2), m(1, 3),
        m(2, 1), m(2, 2), m(2, 3),
        m(3, 1), m(3, 2), m(3, 3)};",
        includes: &["BRepGProp.hxx", "GProp_GProps.hxx", "gp_Mat.hxx"],
        category: "query",
        return_type: ReturnType::VectorDouble,
    },
    MethodSpec {
        name: "containsPoint",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("id"),
            FacadeParam::Double("x"),
            FacadeParam::Double("y"),
            FacadeParam::Double("z"),
            FacadeParam::Double("tolerance"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(id);
const gp_Pnt point(x, y, z);
BRepClass3d_SolidClassifier classifier(shape);
classifier.Perform(point, tolerance);
TopAbs_State state = classifier.State();
return state == TopAbs_ON || (state == TopAbs_IN && !occtwasm::isOutside(shape, point));",
        includes: &[
            "BRepClass3d_SolidClassifier.hxx",
            "gp_Pnt.hxx",
            "point_in_solid.h",
            "TopAbs_State.hxx",
        ],
        category: "query",
        return_type: ReturnType::Bool,
    },
    // Casts many rays at one shape with one intersector, loaded once. Each ray is
    // six values, an origin and a direction whose length is the ray's: a segment
    // from the origin. Each hit is five values: the distance to the nearest
    // crossing of the shape's faces along the ray, its point, and the position
    // of its face among the shape's faces, as subShapesIndexed counts them; -1
    // for the distance and the face where the ray meets nothing.
    MethodSpec {
        name: "castRays",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("id"),
            FacadeParam::VectorDouble("rays"),
            FacadeParam::Double("tolerance"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (rays.size() % 6 != 0) {
    throw std::runtime_error(\"castRays: rays must hold six values each\");
}
TopologyIndex& index = keptTopology(id);
IntCurvesFace_ShapeIntersector intersector;
intersector.Load(get(id), tolerance);
std::vector<double> hits;
hits.reserve(rays.size() / 6 * 5);
for (size_t i = 0; i < rays.size(); i += 6) {
    const gp_Vec direction(rays[i + 3], rays[i + 4], rays[i + 5]);
    const double length = direction.Magnitude();
    if (length > gp::Resolution()) {
        const gp_Lin line(gp_Pnt(rays[i], rays[i + 1], rays[i + 2]), gp_Dir(direction));
        intersector.PerformNearest(line, 0.0, length);
        // A hit at the ray's start makes PerformNearest skip the faces after it, yet its result
        // reads those faces too, which hold no result or an earlier ray's points.
        if (!intersector.IsDone() ||
            (intersector.NbPnt() > 0 && intersector.WParameter(1) <= 0.0)) {
            intersector.Perform(line, 0.0, length);
        }
        if (intersector.IsDone() && intersector.NbPnt() > 0) {
            const gp_Pnt& p = intersector.Pnt(1);
            hits.push_back(intersector.WParameter(1));
            hits.push_back(p.X());
            hits.push_back(p.Y());
            hits.push_back(p.Z());
            hits.push_back(static_cast<double>(index.positionOf(intersector.Face(1))));
            continue;
        }
    }
    hits.push_back(-1.0);
    hits.push_back(0.0);
    hits.push_back(0.0);
    hits.push_back(0.0);
    hits.push_back(-1.0);
}
return hits;",
        includes: &[
            "IntCurvesFace_ShapeIntersector.hxx",
            "gp.hxx",
            "gp_Dir.hxx",
            "gp_Lin.hxx",
            "gp_Pnt.hxx",
            "gp_Vec.hxx",
        ],
        category: "query",
        return_type: ReturnType::VectorDouble,
    },
    MethodSpec {
        name: "getSurfaceCenterOfMass",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("faceId")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& face = get(faceId);
GProp_GProps props;
surfaceProperties(face, props);
gp_Pnt com = props.CentreOfMass();
return {com.X(), com.Y(), com.Z()};",
        includes: &["BRepGProp.hxx", "GProp_GProps.hxx", "gp_Pnt.hxx"],
        category: "query",
        return_type: ReturnType::VectorDouble,
    },
    MethodSpec {
        name: "vertexPosition",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("vertexId")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
gp_Pnt p = BRep_Tool::Pnt(TopoDS::Vertex(get(vertexId)));
return {p.X(), p.Y(), p.Z()};",
        includes: &["BRep_Tool.hxx", "TopoDS.hxx", "gp_Pnt.hxx"],
        category: "query",
        return_type: ReturnType::VectorDouble,
    },
    MethodSpec {
        name: "surfaceType",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("faceId")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepAdaptor_Surface surf(TopoDS::Face(get(faceId)));
return surfaceKindName(surf.GetType());",
        includes: &["BRepAdaptor_Surface.hxx", "GeomAbs_SurfaceType.hxx", "TopoDS.hxx"],
        category: "query",
        return_type: ReturnType::String,
    },
    MethodSpec {
        name: "surfaceData",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("faceId")],
        occt_class: "",
        ctor_args: "",
        // The OCCT readers below only guard their kind with *_Raise_if, which
        // Release compiles away, so they must never run on a kind they do not
        // match. See the header for the params layout.
        setup_code: "\
const auto& shape = get(faceId);
if (shape.IsNull() || shape.ShapeType() != TopAbs_FACE) {
    throw std::runtime_error(\"surfaceData: shape is not a face\");
}
BRepAdaptor_Surface surf(TopoDS::Face(shape));
const GeomAbs_SurfaceType type = surf.GetType();
SurfaceData result;
result.kind = surfaceKindName(type);
auto pushFrame = [&result](const gp_Ax3& frame) {
    const gp_Pnt& p = frame.Location();
    const gp_Dir& a = frame.Direction();
    const gp_Dir& x = frame.XDirection();
    result.params = {p.X(), p.Y(), p.Z(), a.X(), a.Y(), a.Z(), x.X(), x.Y(), x.Z()};
    result.isDirect = frame.Direct();
};
switch (type) {
case GeomAbs_Plane:
    pushFrame(surf.Plane().Position());
    return result;
case GeomAbs_Cylinder: {
    const gp_Cylinder cylinder = surf.Cylinder();
    pushFrame(cylinder.Position());
    result.params.push_back(cylinder.Radius());
    return result;
}
case GeomAbs_Cone: {
    const gp_Cone cone = surf.Cone();
    pushFrame(cone.Position());
    result.params.insert(result.params.end(), {cone.RefRadius(), cone.SemiAngle()});
    return result;
}
case GeomAbs_Sphere: {
    const gp_Sphere sphere = surf.Sphere();
    pushFrame(sphere.Position());
    result.params.push_back(sphere.Radius());
    return result;
}
case GeomAbs_Torus: {
    const gp_Torus torus = surf.Torus();
    pushFrame(torus.Position());
    result.params.insert(result.params.end(), {torus.MajorRadius(), torus.MinorRadius()});
    return result;
}
case GeomAbs_BSplineSurface:
    result.bspline = toNurbsSurfaceData(surf.BSpline());
    result.hasBSpline = true;
    return result;
default:
    break;
}
// No exact parameters to read. Offer a B-spline form where OCCT can make one; failing
// to is not an error. A Bezier converts whole, as a B-spline reads whole. The others
// can be unbounded, so they convert over the face's UV bounds.
try {
    Handle(Geom_BSplineSurface) form;
    if (type == GeomAbs_BezierSurface) {
        form = GeomConvert::SurfaceToBSplineSurface(surf.Bezier());
    } else {
        Handle(Geom_Surface) basis = Handle(Geom_Surface)::DownCast(
            surf.Surface().Surface()->Transformed(surf.Trsf()));
        form = GeomConvert::SurfaceToBSplineSurface(new Geom_RectangularTrimmedSurface(
            basis, surf.FirstUParameter(), surf.LastUParameter(), surf.FirstVParameter(),
            surf.LastVParameter()));
    }
    if (!form.IsNull()) {
        result.bspline = toNurbsSurfaceData(form);
        result.hasBSpline = true;
    }
} catch (const Standard_Failure&) {
}
return result;",
        includes: &[
            "BRepAdaptor_Surface.hxx", "GeomAbs_SurfaceType.hxx", "GeomAdaptor_Surface.hxx",
            "GeomConvert.hxx", "Geom_BSplineSurface.hxx", "Geom_BezierSurface.hxx",
            "Geom_RectangularTrimmedSurface.hxx", "Geom_Surface.hxx", "Standard_Failure.hxx",
            "TopoDS.hxx", "gp_Ax3.hxx", "gp_Cone.hxx", "gp_Cylinder.hxx", "gp_Dir.hxx", "gp_Pln.hxx",
            "gp_Pnt.hxx", "gp_Sphere.hxx", "gp_Torus.hxx",
        ],
        category: "query",
        return_type: ReturnType::SurfaceData,
    },
    MethodSpec {
        name: "surfaceNormal",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("faceId"), FacadeParam::Double("u"), FacadeParam::Double("v"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
TopoDS_Face face = TopoDS::Face(get(faceId));
BRepAdaptor_Surface surf(face);
gp_Pnt pt;
gp_Vec d1u, d1v;
surf.D1(u, v, pt, d1u, d1v);
gp_Vec normal = d1u.Crossed(d1v);
if (normal.Magnitude() > 1e-10) {
    normal.Normalize();
}
// Flip normal for reversed faces (matches OCCT convention)
if (face.Orientation() == TopAbs_REVERSED) {
    normal.Reverse();
}
return {normal.X(), normal.Y(), normal.Z()};",
        includes: &["BRepAdaptor_Surface.hxx", "TopoDS.hxx", "gp_Pnt.hxx", "gp_Vec.hxx"],
        category: "query",
        return_type: ReturnType::VectorDouble,
    },
    MethodSpec {
        name: "pointOnSurface",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("faceId"), FacadeParam::Double("u"), FacadeParam::Double("v"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepAdaptor_Surface surf(TopoDS::Face(get(faceId)));
gp_Pnt pt = surf.Value(u, v);
return {pt.X(), pt.Y(), pt.Z()};",
        includes: &["BRepAdaptor_Surface.hxx", "TopoDS.hxx", "gp_Pnt.hxx"],
        category: "query",
        return_type: ReturnType::VectorDouble,
    },
    MethodSpec {
        name: "outerWire",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("faceId")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
TopoDS_Wire wire = ShapeAnalysis::OuterWire(TopoDS::Face(get(faceId)));
if (wire.IsNull()) {
    throw std::runtime_error(\"outerWire: face has no outer wire\");
}
return store(wire);",
        includes: &["ShapeAnalysis.hxx", "TopoDS.hxx", "TopoDS_Wire.hxx"],
        category: "query",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "getLinearCenterOfMass",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(id);
GProp_GProps props;
BRepGProp::LinearProperties(shape, props);
gp_Pnt com = props.CentreOfMass();
return {com.X(), com.Y(), com.Z()};",
        includes: &["BRepGProp.hxx", "GProp_GProps.hxx", "gp_Pnt.hxx"],
        category: "query",
        return_type: ReturnType::VectorDouble,
    },
    MethodSpec {
        name: "surfaceCurvature",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("faceId"), FacadeParam::Double("u"), FacadeParam::Double("v"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepAdaptor_Surface surf(TopoDS::Face(get(faceId)));
BRepLProp_SLProps props(surf, u, v, 2, 1e-6);
if (!props.IsCurvatureDefined()) {
    throw std::runtime_error(\"surfaceCurvature: curvature not defined at point\");
}
double mean = props.MeanCurvature();
double gaussian = props.GaussianCurvature();
double maxK = props.MaxCurvature();
double minK = props.MinCurvature();
return {mean, gaussian, maxK, minK};",
        includes: &["BRepAdaptor_Surface.hxx", "BRepLProp_SLProps.hxx", "TopoDS.hxx"],
        category: "query",
        return_type: ReturnType::VectorDouble,
    },
    MethodSpec {
        name: "uvBounds",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("faceId")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepAdaptor_Surface surf(TopoDS::Face(get(faceId)));
return {surf.FirstUParameter(), surf.LastUParameter(), surf.FirstVParameter(),
        surf.LastVParameter()};",
        includes: &["BRepAdaptor_Surface.hxx", "TopoDS.hxx"],
        category: "query",
        return_type: ReturnType::VectorDouble,
    },
    MethodSpec {
        name: "getFaceCylinderData",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("faceId")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepAdaptor_Surface surf(TopoDS::Face(get(faceId)));
if (surf.GetType() != GeomAbs_Cylinder) {
    return {};
}
gp_Cylinder cyl = surf.Cylinder();
return {cyl.Radius(), cyl.Direct() ? 1.0 : 0.0};",
        includes: &["BRepAdaptor_Surface.hxx", "GeomAbs_SurfaceType.hxx", "TopoDS.hxx", "gp_Cylinder.hxx"],
        category: "query",
        return_type: ReturnType::VectorDouble,
    },
    MethodSpec {
        name: "reverseSurfaceU",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("faceId")],
        occt_class: "",
        ctor_args: "",
        // Return a new face carrying the U-reversed geometric surface (OCCT
        // Geom_Surface::UReverse). Surfaces are face proxies here, so a caller
        // that later evaluates pointOnSurface(result, u, v) gets
        // origSurface.Value(origSurface.UReversedParameter(u), v) — for a
        // full-period cylinder that is Value(uFirst+uLast-u, v), the
        // reparametrization brepjs needs to sketch onto an indirect
        // (left-handed) cylindrical face. Value() ignores face trimming, so the
        // face bounds only need to be constructible; we map them through the
        // reversal to keep uvBounds() honest.
        setup_code: "\
TopoDS_Face face = TopoDS::Face(get(faceId));
Handle(Geom_Surface) surf = BRep_Tool::Surface(face);
if (surf.IsNull()) {
    throw std::runtime_error(\"reverseSurfaceU: face has no geometric surface\");
}
Standard_Real u1, u2, v1, v2;
BRepTools::UVBounds(face, u1, u2, v1, v2);
Standard_Real ru1 = surf->UReversedParameter(u2);
Standard_Real ru2 = surf->UReversedParameter(u1);
Handle(Geom_Surface) reversed = Handle(Geom_Surface)::DownCast(surf->Copy());
reversed->UReverse();
BRepBuilderAPI_MakeFace mkFace(reversed, ru1, ru2, v1, v2, Precision::Confusion());
if (!mkFace.IsDone()) {
    throw std::runtime_error(\"reverseSurfaceU: face construction failed\");
}
return store(mkFace.Face());",
        includes: &[
            "BRep_Tool.hxx", "BRepBuilderAPI_MakeFace.hxx", "BRepTools.hxx", "Geom_Surface.hxx",
            "Precision.hxx", "TopoDS.hxx", "TopoDS_Face.hxx",
        ],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "uvFromPoint",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("faceId"),
            FacadeParam::Double("x"), FacadeParam::Double("y"), FacadeParam::Double("z"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
TopoDS_Face face = TopoDS::Face(get(faceId));
Handle(Geom_Surface) geomSurf = BRep_Tool::Surface(face);
ShapeAnalysis_Surface sas(geomSurf);
gp_Pnt2d uv = sas.ValueOfUV(gp_Pnt(x, y, z), 1e-6);
return {uv.X(), uv.Y()};",
        includes: &[
            "BRep_Tool.hxx", "Geom_Surface.hxx", "ShapeAnalysis_Surface.hxx",
            "TopoDS.hxx", "gp_Pnt.hxx", "gp_Pnt2d.hxx",
        ],
        category: "query",
        return_type: ReturnType::VectorDouble,
    },
    MethodSpec {
        name: "projectPointOnFace",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("faceId"),
            FacadeParam::Double("x"), FacadeParam::Double("y"), FacadeParam::Double("z"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
TopoDS_Face face = TopoDS::Face(get(faceId));
Handle(Geom_Surface) geomSurf = BRep_Tool::Surface(face);
GeomAPI_ProjectPointOnSurf proj(gp_Pnt(x, y, z), geomSurf);
if (proj.NbPoints() == 0) {
    throw std::runtime_error(\"projectPointOnFace: no projection found\");
}
gp_Pnt nearest = proj.NearestPoint();
double u, v;
proj.LowerDistanceParameters(u, v);
return {nearest.X(), nearest.Y(), nearest.Z(), u, v, proj.LowerDistance()};",
        includes: &[
            "BRep_Tool.hxx", "GeomAPI_ProjectPointOnSurf.hxx", "Geom_Surface.hxx",
            "TopoDS.hxx", "gp_Pnt.hxx",
        ],
        category: "query",
        return_type: ReturnType::VectorDouble,
    },
    MethodSpec {
        name: "classifyPointOnFace",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("faceId"), FacadeParam::Double("u"), FacadeParam::Double("v"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
TopoDS_Face face = TopoDS::Face(get(faceId));
BRepClass_FaceClassifier classifier(face, gp_Pnt2d(u, v), 1e-6);
switch (classifier.State()) {
case TopAbs_IN:
    return \"in\";
case TopAbs_OUT:
    return \"out\";
case TopAbs_ON:
    return \"on\";
default:
    return \"unknown\";
}",
        includes: &["BRepClass_FaceClassifier.hxx", "TopoDS.hxx", "gp_Pnt2d.hxx", "TopAbs_State.hxx"],
        category: "query",
        return_type: ReturnType::String,
    },
    MethodSpec {
        name: "classifyPointOnFaceWithTolerance",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("faceId"), FacadeParam::Double("u"), FacadeParam::Double("v"),
            FacadeParam::Double("tolerance"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (!std::isfinite(u) || !std::isfinite(v)) {
    throw std::runtime_error(\"classifyPointOnFaceWithTolerance: u and v must be finite\");
}
if (!std::isfinite(tolerance) || tolerance < 0.0) {
    throw std::runtime_error(
        \"classifyPointOnFaceWithTolerance: the tolerance must be finite and not negative\");
}
std::string state = classifyPointOnFace(faceId, u, v);
if (state == \"on\") return state;
TopoDS_Face face = TopoDS::Face(get(faceId));
TopoDS_Vertex point = BRepBuilderAPI_MakeVertex(BRepAdaptor_Surface(face, false).Value(u, v));
for (TopExp_Explorer edges(face, TopAbs_EDGE); edges.More(); edges.Next()) {
    BRepExtrema_DistShapeShape distance(point, edges.Current());
    if (!distance.IsDone()) {
        throw std::runtime_error(
            \"classifyPointOnFaceWithTolerance: OCCT gave no distance to an edge of the face\");
    }
    if (distance.Value() <= tolerance) return \"on\";
}
return state;",
        includes: &[
            "BRepAdaptor_Surface.hxx", "BRepBuilderAPI_MakeVertex.hxx",
            "BRepExtrema_DistShapeShape.hxx", "TopExp_Explorer.hxx", "TopoDS.hxx",
            "TopoDS_Vertex.hxx",
        ],
        category: "query",
        return_type: ReturnType::String,
    },
    MethodSpec {
        name: "classifyPoint",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("id"),
            FacadeParam::Double("x"),
            FacadeParam::Double("y"),
            FacadeParam::Double("z"),
            FacadeParam::Double("tolerance"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const gp_Pnt point(x, y, z);
BRepClass3d_SolidClassifier classifier(get(id));
classifier.Perform(point, tolerance);
switch (classifier.State()) {
case TopAbs_IN:
    return occtwasm::isOutside(get(id), point) ? \"out\" : \"in\";
case TopAbs_OUT:
    return \"out\";
case TopAbs_ON:
    return \"on\";
default:
    return \"unknown\";
}",
        includes: &[
            "BRepClass3d_SolidClassifier.hxx",
            "gp_Pnt.hxx",
            "point_in_solid.h",
            "TopAbs_State.hxx",
        ],
        category: "query",
        return_type: ReturnType::String,
    },
    // ── Curve ──────────────────────────────────────────────────────
    MethodSpec {
        name: "curveType",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(id);
GeomAbs_CurveType ctype;
if (shape.ShapeType() == TopAbs_WIRE) {
    BRepAdaptor_CompCurve comp(TopoDS::Wire(shape));
    ctype = comp.GetType();
} else {
    BRepAdaptor_Curve curve(TopoDS::Edge(shape));
    ctype = curve.GetType();
}
return curveKindName(ctype);",
        includes: &[
            "BRepAdaptor_CompCurve.hxx", "BRepAdaptor_Curve.hxx",
            "GeomAbs_CurveType.hxx", "TopoDS.hxx",
        ],
        category: "curve",
        return_type: ReturnType::String,
    },
    MethodSpec {
        name: "curveData",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("edgeId")],
        occt_class: "",
        ctor_args: "",
        // The OCCT readers below only guard their kind with *_Raise_if, which
        // Release compiles away, so they must never run on a kind they do not
        // match. See the header for the params layout.
        setup_code: "\
const auto& shape = get(edgeId);
if (shape.IsNull() || shape.ShapeType() != TopAbs_EDGE) {
    throw std::runtime_error(\"curveData: shape is not an edge\");
}
BRepAdaptor_Curve curve(TopoDS::Edge(shape));
const GeomAbs_CurveType type = curve.GetType();
CurveData result;
result.kind = curveKindName(type);
result.first = curve.FirstParameter();
result.last = curve.LastParameter();
auto pushFrame = [&result](const gp_Ax2& frame) {
    const gp_Pnt& p = frame.Location();
    const gp_Dir& a = frame.Direction();
    const gp_Dir& x = frame.XDirection();
    result.params = {p.X(), p.Y(), p.Z(), a.X(), a.Y(), a.Z(), x.X(), x.Y(), x.Z()};
};
switch (type) {
case GeomAbs_Line: {
    const gp_Lin line = curve.Line();
    const gp_Pnt& p = line.Location();
    const gp_Dir& d = line.Direction();
    result.params = {p.X(), p.Y(), p.Z(), d.X(), d.Y(), d.Z()};
    return result;
}
case GeomAbs_Circle: {
    const gp_Circ circle = curve.Circle();
    pushFrame(circle.Position());
    result.params.push_back(circle.Radius());
    return result;
}
case GeomAbs_Ellipse: {
    const gp_Elips ellipse = curve.Ellipse();
    pushFrame(ellipse.Position());
    result.params.insert(result.params.end(), {ellipse.MajorRadius(), ellipse.MinorRadius()});
    return result;
}
case GeomAbs_Hyperbola: {
    const gp_Hypr hyperbola = curve.Hyperbola();
    pushFrame(hyperbola.Position());
    result.params.insert(result.params.end(), {hyperbola.MajorRadius(), hyperbola.MinorRadius()});
    return result;
}
case GeomAbs_Parabola: {
    const gp_Parab parabola = curve.Parabola();
    pushFrame(parabola.Position());
    result.params.push_back(parabola.Focal());
    return result;
}
case GeomAbs_BSplineCurve:
    result.bspline = toNurbsCurveData(curve.BSpline());
    result.hasBSpline = true;
    return result;
default:
    break;
}
// No exact parameters to read. Offer a B-spline form where OCCT can make one;
// failing to is not an error. An edge with only a pcurve has no 3D curve to convert.
try {
    Handle(Geom_BSplineCurve) form;
    if (type == GeomAbs_BezierCurve) {
        form = GeomConvert::CurveToBSplineCurve(curve.Bezier());
    } else if (curve.Is3DCurve()) {
        Handle(Geom_Curve) basis =
            Handle(Geom_Curve)::DownCast(curve.Curve().Curve()->Transformed(curve.Trsf()));
        form = GeomConvert::CurveToBSplineCurve(
            new Geom_TrimmedCurve(basis, result.first, result.last));
    }
    if (!form.IsNull()) {
        result.bspline = toNurbsCurveData(form);
        result.hasBSpline = true;
    }
} catch (const Standard_Failure&) {
}
return result;",
        includes: &[
            "BRepAdaptor_Curve.hxx", "GeomAbs_CurveType.hxx", "GeomAdaptor_Curve.hxx",
            "GeomConvert.hxx", "Geom_BSplineCurve.hxx", "Geom_BezierCurve.hxx", "Geom_Curve.hxx",
            "Geom_TrimmedCurve.hxx", "Standard_Failure.hxx", "TopoDS.hxx", "gp_Ax2.hxx",
            "gp_Circ.hxx", "gp_Dir.hxx", "gp_Elips.hxx", "gp_Hypr.hxx", "gp_Lin.hxx", "gp_Parab.hxx",
            "gp_Pnt.hxx",
        ],
        category: "curve",
        return_type: ReturnType::CurveData,
    },
    // The pcurve of an edge on a face, in the 2D z=0 encoding of
    // `CurveData`: x/y hold the 2D values, every z is 0, a frame's handedness
    // sits in axis.z (+1 or -1) and bspline poles are [u, v, 0].
    MethodSpec {
        name: "curveOnSurfaceData",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("edgeId"), FacadeParam::ShapeId("faceId")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const TopoDS_Shape& sEdge = get(edgeId);
const TopoDS_Shape& sFace = get(faceId);
if (sEdge.IsNull() || sEdge.ShapeType() != TopAbs_EDGE || sFace.IsNull() || sFace.ShapeType() != TopAbs_FACE)
    throw Standard_DomainError(\"expected (edge, face)\");
// A seam edge stores two pcurves, and its orientation on the face picks one.
const TopoDS_Edge& e = TopoDS::Edge(sEdge);
const TopoDS_Face& f = TopoDS::Face(sFace);
Standard_Real first = 0.0, last = 0.0;
bool isStored = false;
Handle(Geom2d_Curve) c2 = BRep_Tool::CurveOnSurface(e, f, first, last, &isStored);
// On a plane without a stored pcurve, OCCT projects any edge, also one that is not on the face.
if (!isStored) {
    TopExp_Explorer own(f, TopAbs_EDGE);
    while (own.More() && !own.Current().IsSame(e)) own.Next();
    if (!own.More()) c2.Nullify();
}
if (c2.IsNull())
    throw Standard_ConstructionError(\"edge has no stored native pcurve on face\");
Geom2dAdaptor_Curve ga(c2, first, last);
const GeomAbs_CurveType type = ga.GetType();
CurveData result;
result.kind = curveKindName(type);
result.first = first;
result.last = last;
auto pushFrame2D = [&result](const gp_Ax22d& ax, const gp_Pnt2d& loc) {
    const double s = (ax.XDirection().X()*ax.YDirection().Y()
                    - ax.XDirection().Y()*ax.YDirection().X()) >= 0.0 ? 1.0 : -1.0;
    result.params = {loc.X(), loc.Y(), 0.0, 0.0, 0.0, s,
                     ax.XDirection().X(), ax.XDirection().Y(), 0.0};
};
auto fillBspline = [&result](const Handle(Geom2d_BSplineCurve)& b) {
    NurbsCurveData& out = result.bspline;
    out.degree = b->Degree();
    out.rational = b->IsRational();
    out.periodic = b->IsPeriodic();
    out.knots.clear();
    out.multiplicities.clear();
    out.poles.clear();
    out.weights.clear();
    for (int i = 1; i <= b->NbKnots(); ++i) {
        out.knots.push_back(b->Knot(i));
        out.multiplicities.push_back(b->Multiplicity(i));
    }
    for (int i = 1; i <= b->NbPoles(); ++i) {
        out.poles.push_back(b->Pole(i).X());
        out.poles.push_back(b->Pole(i).Y());
        out.poles.push_back(0.0);
        if (out.rational) out.weights.push_back(b->Weight(i));
    }
    result.hasBSpline = true;
};
switch (type) {
case GeomAbs_Line: {
    const gp_Lin2d lin = ga.Line();
    const gp_Pnt2d p = lin.Location();
    const gp_Dir2d d = lin.Direction();
    result.params = {p.X(), p.Y(), 0.0, d.X(), d.Y(), 0.0};
    return result;
}
case GeomAbs_Circle: {
    const gp_Circ2d c = ga.Circle();
    pushFrame2D(c.Position(), c.Location());
    result.params.push_back(c.Radius());
    return result;
}
case GeomAbs_Ellipse: {
    const gp_Elips2d el = ga.Ellipse();
    pushFrame2D(el.Axis(), el.Location());
    result.params.insert(result.params.end(), {el.MajorRadius(), el.MinorRadius()});
    return result;
}
case GeomAbs_Hyperbola: {
    const gp_Hypr2d hy = ga.Hyperbola();
    pushFrame2D(hy.Axis(), hy.Location());
    result.params.insert(result.params.end(), {hy.MajorRadius(), hy.MinorRadius()});
    return result;
}
case GeomAbs_Parabola: {
    const gp_Parab2d pa = ga.Parabola();
    pushFrame2D(pa.Axis(), pa.Location());
    result.params.push_back(pa.Focal());
    return result;
}
case GeomAbs_BSplineCurve:
    fillBspline(ga.BSpline());
    return result;
case GeomAbs_BezierCurve:
    fillBspline(Geom2dConvert::CurveToBSplineCurve(Handle(Geom2d_Curve)(ga.Bezier())));
    return result;
default: {
    try {
        Handle(Geom2d_Curve) trimmed = new Geom2d_TrimmedCurve(c2, first, last);
        Handle(Geom2d_BSplineCurve) conv = Geom2dConvert::CurveToBSplineCurve(trimmed);
        if (!conv.IsNull()) fillBspline(conv);
    } catch (const Standard_Failure&) {
        result.hasBSpline = false;
    }
    return result;
}
}",
        includes: &[
            "BRep_Tool.hxx", "Geom2dAdaptor_Curve.hxx", "Geom2d_Curve.hxx", "Geom2d_BSplineCurve.hxx",
            "Geom2d_BezierCurve.hxx", "Geom2d_TrimmedCurve.hxx", "Geom2dConvert.hxx",
            "Convert_ParameterisationType.hxx", "GeomAbs_CurveType.hxx", "gp_Lin2d.hxx",
            "gp_Dir2d.hxx", "gp_Circ2d.hxx", "gp_Elips2d.hxx", "gp_Hypr2d.hxx", "gp_Parab2d.hxx",
            "gp_Ax22d.hxx", "gp_Pnt2d.hxx", "TopAbs.hxx", "TopExp_Explorer.hxx", "TopoDS.hxx",
            "TopoDS_Shape.hxx", "TopoDS_Edge.hxx", "TopoDS_Face.hxx",
            "Standard_ConstructionError.hxx", "Standard_DomainError.hxx", "Standard_Failure.hxx",
            "vector", "string",
        ],
        category: "curve",
        return_type: ReturnType::CurveData,
    },
    MethodSpec {
        name: "curvePointAtParam",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id"), FacadeParam::Double("param")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(id);
gp_Pnt pt;
if (shape.ShapeType() == TopAbs_WIRE) {
    BRepAdaptor_CompCurve comp(TopoDS::Wire(shape));
    pt = comp.Value(param);
} else {
    BRepAdaptor_Curve curve(TopoDS::Edge(shape));
    pt = curve.Value(param);
}
return {pt.X(), pt.Y(), pt.Z()};",
        includes: &[
            "BRepAdaptor_CompCurve.hxx", "BRepAdaptor_Curve.hxx",
            "TopoDS.hxx", "gp_Pnt.hxx",
        ],
        category: "curve",
        return_type: ReturnType::VectorDouble,
    },
    MethodSpec {
        name: "curveTangent",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id"), FacadeParam::Double("param")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(id);
gp_Pnt pt;
gp_Vec tangent;
if (shape.ShapeType() == TopAbs_WIRE) {
    BRepAdaptor_CompCurve comp(TopoDS::Wire(shape));
    comp.D1(param, pt, tangent);
} else {
    BRepAdaptor_Curve curve(TopoDS::Edge(shape));
    curve.D1(param, pt, tangent);
}
if (tangent.Magnitude() > 1e-10) {
    tangent.Normalize();
}
return {tangent.X(), tangent.Y(), tangent.Z()};",
        includes: &[
            "BRepAdaptor_CompCurve.hxx", "BRepAdaptor_Curve.hxx",
            "TopoDS.hxx", "gp_Pnt.hxx", "gp_Vec.hxx",
        ],
        category: "curve",
        return_type: ReturnType::VectorDouble,
    },
    MethodSpec {
        name: "curveParameters",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(id);
if (shape.ShapeType() == TopAbs_WIRE) {
    BRepAdaptor_CompCurve comp(TopoDS::Wire(shape));
    return {comp.FirstParameter(), comp.LastParameter()};
}
BRepAdaptor_Curve curve(TopoDS::Edge(shape));
return {curve.FirstParameter(), curve.LastParameter()};",
        includes: &["BRepAdaptor_CompCurve.hxx", "BRepAdaptor_Curve.hxx", "TopoDS.hxx"],
        category: "curve",
        return_type: ReturnType::VectorDouble,
    },
    MethodSpec {
        name: "curveIsClosed",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(id);
if (shape.ShapeType() == TopAbs_WIRE) {
    return BRep_Tool::IsClosed(shape);
}
BRepAdaptor_Curve curve(TopoDS::Edge(shape));
return curve.IsClosed();",
        includes: &["BRepAdaptor_Curve.hxx", "BRep_Tool.hxx", "TopoDS.hxx"],
        category: "curve",
        return_type: ReturnType::Bool,
    },
    MethodSpec {
        name: "curveLength",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(id);
if (shape.ShapeType() == TopAbs_WIRE) {
    BRepAdaptor_CompCurve comp(TopoDS::Wire(shape));
    return GCPnts_AbscissaPoint::Length(comp);
}
BRepAdaptor_Curve curve(TopoDS::Edge(shape));
return GCPnts_AbscissaPoint::Length(curve);",
        includes: &[
            "BRepAdaptor_CompCurve.hxx", "BRepAdaptor_Curve.hxx",
            "GCPnts_AbscissaPoint.hxx", "TopoDS.hxx",
        ],
        category: "curve",
        return_type: ReturnType::Double,
    },
    MethodSpec {
        name: "interpolatePoints",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::VectorDouble("flatPoints"), FacadeParam::Bool("periodic")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
int nPts = static_cast<int>(flatPoints.size()) / 3;
if (nPts < 2) {
    throw std::runtime_error(\"interpolatePoints: need at least 2 points\");
}

Handle(NCollection_HArray1<gp_Pnt>) pts = new NCollection_HArray1<gp_Pnt>(1, nPts);
for (int i = 0; i < nPts; i++) {
    pts->SetValue(i + 1,
                  gp_Pnt(flatPoints[i * 3], flatPoints[i * 3 + 1], flatPoints[i * 3 + 2]));
}

GeomAPI_Interpolate interp(pts, periodic, 1e-6);
interp.Perform();
if (!interp.IsDone()) {
    throw std::runtime_error(\"interpolatePoints: interpolation failed\");
}

BRepBuilderAPI_MakeEdge edgeMaker(interp.Curve());
if (!edgeMaker.IsDone()) {
    throw std::runtime_error(\"interpolatePoints: edge construction failed\");
}
return store(edgeMaker.Shape());",
        includes: &[
            "BRepBuilderAPI_MakeEdge.hxx", "GeomAPI_Interpolate.hxx",
            "NCollection_HArray1.hxx", "gp_Pnt.hxx",
        ],
        category: "curve",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "interpolatePointsWithTangents",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::VectorDouble("flatPoints"),
            FacadeParam::Double("startTanX"),
            FacadeParam::Double("startTanY"),
            FacadeParam::Double("startTanZ"),
            FacadeParam::Double("endTanX"),
            FacadeParam::Double("endTanY"),
            FacadeParam::Double("endTanZ"),
        ],
        occt_class: "",
        ctor_args: "",
        // Cubic interpolation through the points with clamped end tangents.
        setup_code: "\
int nPts = static_cast<int>(flatPoints.size()) / 3;
if (nPts < 2) {
    throw std::runtime_error(\"interpolatePointsWithTangents: need at least 2 points\");
}
Handle(NCollection_HArray1<gp_Pnt>) pts = new NCollection_HArray1<gp_Pnt>(1, nPts);
for (int i = 0; i < nPts; i++) {
    pts->SetValue(i + 1,
                  gp_Pnt(flatPoints[i * 3], flatPoints[i * 3 + 1], flatPoints[i * 3 + 2]));
}
GeomAPI_Interpolate interp(pts, false, 1e-6);
gp_Vec startTan(startTanX, startTanY, startTanZ);
gp_Vec endTan(endTanX, endTanY, endTanZ);
interp.Load(startTan, endTan, Standard_True);
interp.Perform();
if (!interp.IsDone()) {
    throw std::runtime_error(\"interpolatePointsWithTangents: interpolation failed\");
}
BRepBuilderAPI_MakeEdge edgeMaker(interp.Curve());
if (!edgeMaker.IsDone()) {
    throw std::runtime_error(\"interpolatePointsWithTangents: edge construction failed\");
}
return store(edgeMaker.Shape());",
        includes: &[
            "BRepBuilderAPI_MakeEdge.hxx", "GeomAPI_Interpolate.hxx",
            "NCollection_HArray1.hxx", "gp_Pnt.hxx", "gp_Vec.hxx",
        ],
        category: "curve",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "projectPointOnEdge",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("edgeId"),
            FacadeParam::Double("x"),
            FacadeParam::Double("y"),
            FacadeParam::Double("z"),
        ],
        occt_class: "",
        ctor_args: "",
        // Returns [cpX, cpY, cpZ, tangentX, tangentY, tangentZ, parameter].
        setup_code: "\
TopoDS_Edge edge = TopoDS::Edge(get(edgeId));
double first, last;
Handle(Geom_Curve) curve = BRep_Tool::Curve(edge, first, last);
if (curve.IsNull()) {
    throw std::runtime_error(\"projectPointOnEdge: edge has no 3D curve\");
}
double param = nearestParameter(curve, first, last, gp_Pnt(x, y, z));
gp_Pnt cp;
gp_Vec tan;
curve->D1(param, cp, tan);
return {cp.X(), cp.Y(), cp.Z(), tan.X(), tan.Y(), tan.Z(), param};",
        includes: &[
            "BRep_Tool.hxx", "Geom_Curve.hxx",
            "TopoDS.hxx", "gp_Pnt.hxx", "gp_Vec.hxx",
        ],
        category: "curve",
        return_type: ReturnType::VectorDouble,
    },
    MethodSpec {
        name: "curveIsPeriodic",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(id);
if (shape.ShapeType() == TopAbs_WIRE) {
    BRepAdaptor_CompCurve comp(TopoDS::Wire(shape));
    return comp.IsPeriodic();
}
BRepAdaptor_Curve curve(TopoDS::Edge(shape));
return curve.IsPeriodic();",
        includes: &["BRepAdaptor_CompCurve.hxx", "BRepAdaptor_Curve.hxx", "TopoDS.hxx"],
        category: "curve",
        return_type: ReturnType::Bool,
    },
    MethodSpec {
        name: "approximatePoints",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::VectorDouble("flatPoints"), FacadeParam::Double("tolerance")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const std::vector<gp_Pnt> stops = distinctPoints(flatPoints);
const int nPts = static_cast<int>(stops.size());
if (nPts < 2) {
    throw std::runtime_error(\"approximatePoints: need at least 2 points in different places\");
}

const NCollection_Array1<gp_Pnt> pts(stops.front(), 1, nPts);
GeomAPI_PointsToBSpline approx(pts, 3, 8, GeomAbs_C2, tolerance);
if (!approx.IsDone()) {
    throw std::runtime_error(\"approximatePoints: approximation failed\");
}
Handle(Geom_BSplineCurve) curve = approx.Curve();
const Handle(Geom_BSplineCurve) calm = calmCubic(stops);
if (swings(curve, calm)) {
    curve = calm;
}

BRepBuilderAPI_MakeEdge edgeMaker(curve);
if (!edgeMaker.IsDone()) {
    throw std::runtime_error(\"approximatePoints: edge construction failed\");
}
return store(edgeMaker.Shape());",
        includes: &[
            "BRepBuilderAPI_MakeEdge.hxx", "GeomAPI_PointsToBSpline.hxx", "Geom_BSplineCurve.hxx",
            "GeomAbs_Shape.hxx", "NCollection_Array1.hxx", "gp_Pnt.hxx",
        ],
        category: "curve",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "approximatePointsWithOptions",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::VectorDouble("flatPoints"),
            FacadeParam::Double("tolerance"),
            FacadeParam::Int("minDegree"),
            FacadeParam::Int("maxDegree"),
            FacadeParam::VectorDouble("smoothingWeights"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const bool smooth = !smoothingWeights.empty();
for (double value : flatPoints) {
    if (!std::isfinite(value)) {
        throw std::runtime_error(\"approximatePointsWithOptions: every point must be finite\");
    }
}
if (!std::isfinite(tolerance) || tolerance <= 0.0) {
    throw std::runtime_error(
        \"approximatePointsWithOptions: the tolerance must be positive and finite\");
}
const std::vector<gp_Pnt> stops = distinctPoints(flatPoints);
const int count = static_cast<int>(stops.size());
if (count < (smooth ? 3 : 2)) {
    throw std::runtime_error(\"approximatePointsWithOptions: need at least 2 points in \"
                             \"different places, or 3 with smoothing\");
}

const NCollection_Array1<gp_Pnt> pts(stops.front(), 1, count);

GeomAPI_PointsToBSpline approx;
if (smooth) {
    double total = 0.0;
    for (double weight : smoothingWeights) {
        if (!std::isfinite(weight) || weight < 0.0) {
            throw std::runtime_error(
                \"approximatePointsWithOptions: the smoothing weights must be finite and not negative\");
        }
        total += weight;
    }
    if (smoothingWeights.size() != 3 || !std::isfinite(total) || total <= 0.0) {
        throw std::runtime_error(
            \"approximatePointsWithOptions: smoothing needs 3 weights with a sum above 0\");
    }
    // The limits of the C2 Hermite-Jacobi base and of the tables in FEmTool_Linear*.
    if (maxDegree < 6 || maxDegree > 14) {
        throw std::runtime_error(
            \"approximatePointsWithOptions: with smoothing, maxDegree must be from 6 to 14\");
    }
    approx.Init(pts, smoothingWeights[0], smoothingWeights[1], smoothingWeights[2], maxDegree,
                GeomAbs_C2, tolerance);
} else {
    // OCCT does not return when the minimum degree is above the maximum degree, and
    // it evaluates a B-spline above degree 14 with a growing error.
    if (minDegree < 1 || minDegree > maxDegree || maxDegree > 14) {
        throw std::runtime_error(
            \"approximatePointsWithOptions: the degrees must be 1 <= minDegree <= maxDegree <= 14\");
    }
    approx.Init(pts, minDegree, maxDegree, GeomAbs_C2, tolerance);
}
if (!approx.IsDone()) {
    throw std::runtime_error(\"approximatePointsWithOptions: approximation failed\");
}
Handle(Geom_BSplineCurve) curve = approx.Curve();
const auto isFinite = [](const Handle(Geom_BSplineCurve)& c) {
    for (int i = 1; i <= c->NbPoles(); i++) {
        const gp_Pnt pole = c->Pole(i);
        if (!std::isfinite(pole.X()) || !std::isfinite(pole.Y()) || !std::isfinite(pole.Z())) {
            return false;
        }
    }
    return true;
};

// With almost as many poles as points, the fit can be near each point and swing
// between them. Compare it with the cubic through the points.
if (!smooth) {
    std::vector<double> lengths{0.0};
    for (int i = 1; i < count; i++) {
        lengths.push_back(lengths.back() + stops[i - 1].Distance(stops[i]));
    }
    if (!std::isfinite(lengths.back())) {
        throw std::runtime_error(
            \"approximatePointsWithOptions: the points are too far from each other\");
    }
    const Handle(Geom_BSplineCurve) cubic = cubicThrough(stops);
    if (cubic.IsNull()) {
        throw std::runtime_error(\"approximatePointsWithOptions: interpolation failed\");
    }

    // Goes along a curve from point to point. `miss` is the largest distance from a
    // point to the curve, `bulge` from the curve to the line between two points.
    const auto measure = [&](const Handle(Geom_BSplineCurve)& c, double& miss, double& bulge) {
        miss = bulge = 0.0;
        const double end = c->LastParameter();
        double from = 0.0;
        for (int i = 0; i < count; i++) {
            double at = lengths[i] / lengths.back() * end;
            double gap = c->Value(at).Distance(stops[i]);
            for (int step = 0; step < 10 && i > 0 && i < count - 1; step++) {
                gp_Pnt foot;
                gp_Vec tangent;
                c->D1(at, foot, tangent);
                const double move =
                    gp_Vec(foot, stops[i]).Dot(tangent) / tangent.SquareMagnitude();
                if (!std::isfinite(move)) break;
                const double next = std::clamp(at + move, 0.0, end);
                const double nextGap = c->Value(next).Distance(stops[i]);
                if (!(nextGap < gap)) break;
                at = next;
                gap = nextGap;
            }
            miss = std::max(miss, gap);
            for (int j = 1; j < 8 && i > 0; j++) {
                const gp_Vec line(stops[i - 1], stops[i]);
                const gp_Vec offset(stops[i - 1], c->Value(from + (at - from) * j / 8));
                const double along =
                    std::clamp(offset.Dot(line) / line.SquareMagnitude(), 0.0, 1.0);
                bulge = std::max(bulge, (offset - line * along).Magnitude());
            }
            from = at;
        }
    };

    const double limit = std::max(tolerance, Precision::Confusion());
    double cubicMiss, cubicBulge, miss, bulge;
    measure(cubic, cubicMiss, cubicBulge);
    bool keep = isFinite(curve);
    if (keep) {
        measure(curve, miss, bulge);
        // A calm fit bulges about as much as the cubic, plus its distance from the
        // points. A fit that swings has a bulge many times larger.
        keep = miss <= limit && bulge <= 2.0 * (cubicBulge + limit);
    }
    if (!keep) {
        if (!(cubicMiss <= limit)) {
            throw std::runtime_error(
                \"approximatePointsWithOptions: no curve is within the tolerance of each point\");
        }
        curve = cubic;
    }
}
if (!isFinite(curve)) {
    throw std::runtime_error(\"approximatePointsWithOptions: a pole of the curve is not finite\");
}
const Handle(Geom_BSplineCurve) calm = calmCubic(stops);
if (swings(curve, calm)) {
    if (smooth) {
        throw std::runtime_error(\"approximatePointsWithOptions: the smooth curve swings between \"
                                 \"the points; add points where they are far apart\");
    }
    curve = calm;
}

BRepBuilderAPI_MakeEdge edgeMaker(curve);
if (!edgeMaker.IsDone()) {
    throw std::runtime_error(\"approximatePointsWithOptions: edge construction failed\");
}
return store(edgeMaker.Shape());",
        includes: &[
            "BRepBuilderAPI_MakeEdge.hxx", "GeomAPI_PointsToBSpline.hxx", "Geom_BSplineCurve.hxx",
            "GeomAbs_Shape.hxx", "NCollection_Array1.hxx", "Precision.hxx", "gp_Pnt.hxx",
            "gp_Vec.hxx",
        ],
        category: "curve",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "liftCurve2dToPlane",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::VectorDouble("flatPoints2d"),
            FacadeParam::Double("planeOx"), FacadeParam::Double("planeOy"), FacadeParam::Double("planeOz"),
            FacadeParam::Double("planeZx"), FacadeParam::Double("planeZy"), FacadeParam::Double("planeZz"),
            FacadeParam::Double("planeXx"), FacadeParam::Double("planeXy"), FacadeParam::Double("planeXz"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
int nPts = static_cast<int>(flatPoints2d.size()) / 2;
if (nPts < 2) {
    throw std::runtime_error(\"liftCurve2dToPlane: need at least 2 points\");
}

// Build the plane from origin + Z-axis + X-axis
gp_Pnt origin(planeOx, planeOy, planeOz);
gp_Dir zDir(planeZx, planeZy, planeZz);
gp_Dir xDir(planeXx, planeXy, planeXz);
gp_Ax3 ax3(origin, zDir, xDir);
gp_Pln plane(ax3);

// Create 2D points array
Handle(NCollection_HArray1<gp_Pnt2d>) pts2d = new NCollection_HArray1<gp_Pnt2d>(1, nPts);
for (int i = 0; i < nPts; i++) {
    pts2d->SetValue(i + 1, gp_Pnt2d(flatPoints2d[i * 2], flatPoints2d[i * 2 + 1]));
}

// Interpolate through the 2D points
Geom2dAPI_Interpolate interp(pts2d, false, 1e-6);
interp.Perform();
if (!interp.IsDone()) {
    throw std::runtime_error(\"liftCurve2dToPlane: 2D interpolation failed\");
}

// Build 3D edge from 2D curve on plane
Handle(Geom_Surface) surface = new Geom_Plane(plane);
BRepBuilderAPI_MakeEdge edgeMaker(interp.Curve(), surface);
if (!edgeMaker.IsDone()) {
    throw std::runtime_error(\"liftCurve2dToPlane: edge construction failed\");
}
return store(edgeMaker.Shape());",
        includes: &[
            "BRepBuilderAPI_MakeEdge.hxx", "Geom2dAPI_Interpolate.hxx",
            "Geom2d_BSplineCurve.hxx", "Geom_Plane.hxx", "NCollection_HArray1.hxx",
            "gp_Ax3.hxx", "gp_Dir.hxx", "gp_Pln.hxx", "gp_Pnt.hxx", "gp_Pnt2d.hxx",
        ],
        category: "curve",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "getNurbsCurveData",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("edgeId")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepAdaptor_Curve adaptor(TopoDS::Edge(get(edgeId)));
Handle(Geom_BSplineCurve) bspline;
if (adaptor.GetType() == GeomAbs_BSplineCurve) {
    bspline = adaptor.BSpline();
} else if (adaptor.GetType() == GeomAbs_BezierCurve) {
    bspline = GeomConvert::CurveToBSplineCurve(adaptor.Bezier());
} else {
    throw std::runtime_error(\"getNurbsCurveData: edge is not a BSpline or Bezier curve\");
}
return toNurbsCurveData(bspline);",
        includes: &[
            "BRepAdaptor_Curve.hxx", "GeomAbs_CurveType.hxx",
            "Geom_BSplineCurve.hxx", "Geom_BezierCurve.hxx", "GeomConvert.hxx",
            "TopoDS.hxx", "gp_Pnt.hxx",
        ],
        category: "curve",
        return_type: ReturnType::NurbsCurveData,
    },
    MethodSpec {
        name: "curveDegreeElevate",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("edgeId"), FacadeParam::Int("elevateBy")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepAdaptor_Curve adaptor(TopoDS::Edge(get(edgeId)));
Handle(Geom_BSplineCurve) bspline;
if (adaptor.GetType() == GeomAbs_BSplineCurve) {
    bspline = Handle(Geom_BSplineCurve)::DownCast(adaptor.BSpline()->Copy());
} else if (adaptor.GetType() == GeomAbs_BezierCurve) {
    bspline = GeomConvert::CurveToBSplineCurve(adaptor.Bezier());
} else {
    throw std::runtime_error(\"curveDegreeElevate: edge is not a BSpline or Bezier curve\");
}
bspline->IncreaseDegree(bspline->Degree() + elevateBy);
BRepBuilderAPI_MakeEdge maker(bspline);
if (!maker.IsDone()) {
    throw std::runtime_error(\"curveDegreeElevate: edge construction failed\");
}
return store(maker.Shape());",
        includes: &[
            "BRepAdaptor_Curve.hxx", "BRepBuilderAPI_MakeEdge.hxx",
            "GeomAbs_CurveType.hxx", "Geom_BSplineCurve.hxx",
            "Geom_BezierCurve.hxx", "GeomConvert.hxx", "TopoDS.hxx",
        ],
        category: "curve",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "curveKnotInsert",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("edgeId"),
            FacadeParam::Double("knot"),
            FacadeParam::Int("times"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepAdaptor_Curve adaptor(TopoDS::Edge(get(edgeId)));
Handle(Geom_BSplineCurve) bspline;
if (adaptor.GetType() == GeomAbs_BSplineCurve) {
    bspline = Handle(Geom_BSplineCurve)::DownCast(adaptor.BSpline()->Copy());
} else if (adaptor.GetType() == GeomAbs_BezierCurve) {
    bspline = GeomConvert::CurveToBSplineCurve(adaptor.Bezier());
} else {
    throw std::runtime_error(\"curveKnotInsert: edge is not a BSpline or Bezier curve\");
}
bspline->InsertKnot(knot, times, Precision::Confusion());
BRepBuilderAPI_MakeEdge maker(bspline);
if (!maker.IsDone()) {
    throw std::runtime_error(\"curveKnotInsert: edge construction failed\");
}
return store(maker.Shape());",
        includes: &[
            "BRepAdaptor_Curve.hxx", "BRepBuilderAPI_MakeEdge.hxx",
            "GeomAbs_CurveType.hxx", "Geom_BSplineCurve.hxx",
            "Geom_BezierCurve.hxx", "GeomConvert.hxx", "Precision.hxx", "TopoDS.hxx",
        ],
        category: "curve",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "curveKnotRemove",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("edgeId"),
            FacadeParam::Double("knot"),
            FacadeParam::Double("tolerance"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepAdaptor_Curve adaptor(TopoDS::Edge(get(edgeId)));
Handle(Geom_BSplineCurve) bspline;
if (adaptor.GetType() == GeomAbs_BSplineCurve) {
    bspline = Handle(Geom_BSplineCurve)::DownCast(adaptor.BSpline()->Copy());
} else if (adaptor.GetType() == GeomAbs_BezierCurve) {
    bspline = GeomConvert::CurveToBSplineCurve(adaptor.Bezier());
} else {
    throw std::runtime_error(\"curveKnotRemove: edge is not a BSpline or Bezier curve\");
}
int index = 0;
for (int i = 1; i <= bspline->NbKnots(); i++) {
    if (std::abs(bspline->Knot(i) - knot) <= tolerance) {
        index = i;
        break;
    }
}
if (index == 0) {
    throw std::runtime_error(\"curveKnotRemove: knot value not found\");
}
int mult = bspline->Multiplicity(index);
if (!bspline->RemoveKnot(index, mult - 1, tolerance)) {
    throw std::runtime_error(\"curveKnotRemove: knot cannot be removed within tolerance\");
}
BRepBuilderAPI_MakeEdge maker(bspline);
if (!maker.IsDone()) {
    throw std::runtime_error(\"curveKnotRemove: edge construction failed\");
}
return store(maker.Shape());",
        includes: &[
            "BRepAdaptor_Curve.hxx", "BRepBuilderAPI_MakeEdge.hxx", "cmath",
            "GeomAbs_CurveType.hxx", "Geom_BSplineCurve.hxx",
            "Geom_BezierCurve.hxx", "GeomConvert.hxx", "TopoDS.hxx",
        ],
        category: "curve",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "curveSplit",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("edgeId"), FacadeParam::Double("param")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepAdaptor_Curve adaptor(TopoDS::Edge(get(edgeId)));
Handle(Geom_BSplineCurve) base;
if (adaptor.GetType() == GeomAbs_BSplineCurve) {
    base = adaptor.BSpline();
} else if (adaptor.GetType() == GeomAbs_BezierCurve) {
    base = GeomConvert::CurveToBSplineCurve(adaptor.Bezier());
} else {
    throw std::runtime_error(\"curveSplit: edge is not a BSpline or Bezier curve\");
}
double first = base->FirstParameter();
double last = base->LastParameter();
if (param <= first || param >= last) {
    throw std::runtime_error(\"curveSplit: parameter out of range\");
}
Handle(Geom_BSplineCurve) left = Handle(Geom_BSplineCurve)::DownCast(base->Copy());
Handle(Geom_BSplineCurve) right = Handle(Geom_BSplineCurve)::DownCast(base->Copy());
left->Segment(first, param);
right->Segment(param, last);
BRepBuilderAPI_MakeEdge leftMaker(left);
BRepBuilderAPI_MakeEdge rightMaker(right);
if (!leftMaker.IsDone() || !rightMaker.IsDone()) {
    throw std::runtime_error(\"curveSplit: edge construction failed\");
}
std::vector<uint32_t> result;
result.push_back(store(leftMaker.Shape()));
result.push_back(store(rightMaker.Shape()));
return result;",
        includes: &[
            "BRepAdaptor_Curve.hxx", "BRepBuilderAPI_MakeEdge.hxx",
            "GeomAbs_CurveType.hxx", "Geom_BSplineCurve.hxx",
            "Geom_BezierCurve.hxx", "GeomConvert.hxx", "TopoDS.hxx",
        ],
        category: "curve",
        return_type: ReturnType::VectorShapeIds,
    },
    MethodSpec {
        name: "curveKnotSetMultiplicity",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("edgeId"),
            FacadeParam::Int("knotIndex"),
            FacadeParam::Int("multiplicity"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const TopoDS_Edge& edge = TopoDS::Edge(get(edgeId));
BRepAdaptor_Curve adaptor(edge);
Handle(Geom_BSplineCurve) bspline;
if (adaptor.GetType() == GeomAbs_BSplineCurve) {
    bspline = Handle(Geom_BSplineCurve)::DownCast(adaptor.BSpline()->Copy());
} else if (adaptor.GetType() == GeomAbs_BezierCurve) {
    bspline = GeomConvert::CurveToBSplineCurve(adaptor.Bezier());
} else {
    throw std::runtime_error(\"curveKnotSetMultiplicity: edge is not a BSpline or Bezier curve\");
}
int nbKnots = bspline->NbKnots();
if (knotIndex < 1 || knotIndex > nbKnots) {
    throw std::runtime_error(\"curveKnotSetMultiplicity: knotIndex out of range\");
}
bool endKnot = knotIndex <= bspline->FirstUKnotIndex() || knotIndex >= bspline->LastUKnotIndex();
if (!bspline->IsPeriodic() && endKnot) {
    throw std::runtime_error(\"curveKnotSetMultiplicity: an end knot's multiplicity is fixed\");
}
int degree = bspline->Degree();
if (multiplicity < 0 || multiplicity > degree) {
    throw std::runtime_error(\"curveKnotSetMultiplicity: multiplicity must be in [0, degree]\");
}
int current = bspline->Multiplicity(knotIndex);
if (multiplicity > current) {
    bspline->IncreaseMultiplicity(knotIndex, multiplicity);
} else if (multiplicity < current &&
           !bspline->RemoveKnot(knotIndex, multiplicity, Precision::Confusion())) {
    throw std::runtime_error(
        \"curveKnotSetMultiplicity: lowering this multiplicity changes the curve shape\");
}
BRepBuilderAPI_MakeEdge maker(bspline, adaptor.FirstParameter(), adaptor.LastParameter());
if (!maker.IsDone()) {
    throw std::runtime_error(\"curveKnotSetMultiplicity: edge construction failed\");
}
TopoDS_Shape result = maker.Shape();
result.Orientation(edge.Orientation());
return store(result);",
        includes: &[
            "BRepAdaptor_Curve.hxx", "BRepBuilderAPI_MakeEdge.hxx",
            "GeomAbs_CurveType.hxx", "Geom_BSplineCurve.hxx",
            "Geom_BezierCurve.hxx", "GeomConvert.hxx", "Precision.hxx", "TopoDS.hxx",
        ],
        category: "curve",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "curveDegreeReduce",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("edgeId"),
            FacadeParam::Int("targetDegree"),
            FacadeParam::Double("tolerance"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const TopoDS_Edge& edge = TopoDS::Edge(get(edgeId));
BRepAdaptor_Curve adaptor(edge);
Handle(Geom_BSplineCurve) bspline;
if (adaptor.GetType() == GeomAbs_BSplineCurve) {
    bspline = Handle(Geom_BSplineCurve)::DownCast(adaptor.BSpline()->Copy());
} else if (adaptor.GetType() == GeomAbs_BezierCurve) {
    bspline = GeomConvert::CurveToBSplineCurve(adaptor.Bezier());
} else {
    throw std::runtime_error(\"curveDegreeReduce: edge is not a BSpline or Bezier curve\");
}
if (!std::isfinite(tolerance) || tolerance <= 0.0) {
    throw std::runtime_error(\"curveDegreeReduce: tolerance must be positive and finite\");
}
int currentDegree = bspline->Degree();
if (targetDegree < 1) {
    throw std::runtime_error(\"curveDegreeReduce: targetDegree must be >= 1\");
}
if (targetDegree >= currentDegree) {
    throw std::runtime_error(\"curveDegreeReduce: targetDegree must be < current degree\");
}
Handle(GeomAdaptor_Curve) hCurve =
    new GeomAdaptor_Curve(bspline, adaptor.FirstParameter(), adaptor.LastParameter());
Approx_Curve3d approx(hCurve, tolerance, GeomAbs_C0, 20, targetDegree);
if (!approx.IsDone()) {
    if (approx.HasResult()) {
        throw std::runtime_error(\"curveDegreeReduce: approximation result is outside tolerance\");
    }
    throw std::runtime_error(\"curveDegreeReduce: approximation failed\");
}
Handle(Geom_BSplineCurve) result = Handle(Geom_BSplineCurve)::DownCast(approx.Curve());
if (result.IsNull()) {
    throw std::runtime_error(\"curveDegreeReduce: approximation did not produce a BSpline curve\");
}
BRepBuilderAPI_MakeEdge maker(result);
if (!maker.IsDone()) {
    throw std::runtime_error(\"curveDegreeReduce: edge construction failed\");
}
TopoDS_Shape reduced = maker.Shape();
reduced.Orientation(edge.Orientation());
return store(reduced);",
        includes: &[
            "Approx_Curve3d.hxx", "BRepAdaptor_Curve.hxx", "BRepBuilderAPI_MakeEdge.hxx",
            "GeomAbs_CurveType.hxx", "Geom_BSplineCurve.hxx",
            "Geom_BezierCurve.hxx", "GeomConvert.hxx", "GeomAdaptor_Curve.hxx",
            "TopoDS.hxx",
        ],
        category: "curve",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "hasTriangulation",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
for (TopExp_Explorer ex(get(id), TopAbs_FACE); ex.More(); ex.Next()) {
    TopLoc_Location loc;
    auto tri = BRep_Tool::Triangulation(TopoDS::Face(ex.Current()), loc);
    if (!tri.IsNull())
        return true;
}
return false;",
        includes: &[
            "BRep_Tool.hxx", "Poly_Triangulation.hxx",
            "TopExp_Explorer.hxx", "TopoDS.hxx",
        ],
        category: "query",
        return_type: ReturnType::Bool,
    },
    MethodSpec {
        name: "queryBatch",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::VectorShapeIds("ids")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
std::vector<double> result;
result.reserve(ids.size() * 14);
// The bounding box is taken with useTriangulation = false. Left at the
// BRepBndLib default of true it reads the triangulation a previous
// tessellate() wrote into the shape, so the same shape reports a different
// box before and after it is rendered -- with nothing in the call to say so.
// getBoundingBox/getBoundingBoxLoose already make the choice explicit; this
// makes queryBatch agree with them.
for (size_t i = 0; i < ids.size(); i++) {
    const auto& shape = get(ids[i]);
    GProp_GProps volume;
    volumeProperties(shape, volume);
    result.push_back(volume.Mass());
    { GProp_GProps props; surfaceProperties(shape, props); result.push_back(props.Mass()); }
    { Bnd_Box box; BRepBndLib::Add(shape, box, false);
      if (box.IsVoid()) { for (int j = 0; j < 6; j++) result.push_back(0.0); }
      else { double xmin,ymin,zmin,xmax,ymax,zmax; box.Get(xmin,ymin,zmin,xmax,ymax,zmax);
             result.push_back(xmin); result.push_back(ymin); result.push_back(zmin);
             result.push_back(xmax); result.push_back(ymax); result.push_back(zmax); } }
    { gp_Pnt com = volume.CentreOfMass();
      result.push_back(com.X()); result.push_back(com.Y()); result.push_back(com.Z()); }
    result.push_back(static_cast<double>(shape.ShapeType()));
    { BRepCheck_Analyzer checker(shape); result.push_back(checker.IsValid() ? 1.0 : 0.0); }
    // Reserved: the crate and raw callers read rows of 14 values.
    result.push_back(0.0);
}
return result;",
        includes: &["GProp_GProps.hxx", "BRepGProp.hxx", "Bnd_Box.hxx", "BRepBndLib.hxx", "BRepCheck_Analyzer.hxx"],
        category: "query",
        return_type: ReturnType::VectorDouble,
    },
    // ── Sweeps ──────────────────────────────────────────────────
    MethodSpec {
        name: "pipe",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("profileId"),
            FacadeParam::ShapeId("spineId"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
requireSweepWire(get(spineId), \"pipe\", \"spine\");
requireSweepProfile(get(profileId), \"pipe\");
BRepOffsetAPI_MakePipe maker(TopoDS::Wire(get(spineId)), get(profileId));
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(\"pipe: operation failed\");
}
return store(maker.Shape());",
        includes: &["BRepOffsetAPI_MakePipe.hxx", "TopoDS.hxx"],
        category: "sweep",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "simplePipe",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("profileId"),
            FacadeParam::ShapeId("spineId"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "return pipe(profileId, spineId);",
        includes: &[],
        category: "sweep",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "revolveVec",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("shapeId"),
            FacadeParam::Double("cx"),
            FacadeParam::Double("cy"),
            FacadeParam::Double("cz"),
            FacadeParam::Double("dx"),
            FacadeParam::Double("dy"),
            FacadeParam::Double("dz"),
            FacadeParam::Double("angle"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "return revolve(shapeId, cx, cy, cz, dx, dy, dz, angle);",
        includes: &[],
        category: "sweep",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "loft",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::VectorShapeIds("wireIds"),
            FacadeParam::Bool("isSolid"),
            FacadeParam::Bool("ruled"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepOffsetAPI_ThruSections maker(isSolid, ruled);
std::vector<TopoDS_Shape> wires;
for (uint32_t wid : wireIds) wires.push_back(get(wid));
addLoftSections(maker, wires);
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(\"loft: operation failed\");
}
return store(straightenEdges(maker.Shape()));",
        includes: &["BRepOffsetAPI_ThruSections.hxx", "TopoDS.hxx"],
        category: "sweep",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "loftWithVertices",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::VectorShapeIds("wireIds"),
            FacadeParam::Bool("isSolid"),
            FacadeParam::Bool("ruled"),
            FacadeParam::ShapeId("startVertexId"),
            FacadeParam::ShapeId("endVertexId"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepOffsetAPI_ThruSections maker(isSolid, ruled);
if (startVertexId != 0) {
    maker.AddVertex(TopoDS::Vertex(get(startVertexId)));
}
std::vector<TopoDS_Shape> wires;
for (uint32_t wid : wireIds) wires.push_back(get(wid));
addLoftSections(maker, wires);
if (endVertexId != 0) {
    maker.AddVertex(TopoDS::Vertex(get(endVertexId)));
}
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(\"loftWithVertices: operation failed\");
}
return store(straightenEdges(maker.Shape()));",
        includes: &["BRepOffsetAPI_ThruSections.hxx", "TopoDS.hxx"],
        category: "sweep",
        return_type: ReturnType::ShapeId,
    },
    // A scoop where `fillet` would round: a circle of `radius` swept along each edge, cut out.
    MethodSpec {
        name: "filletConcave",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("solidId"),
            FacadeParam::VectorShapeIds("edgeIds"),
            FacadeParam::Double("radius"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
std::vector<TopoDS_Shape> edges;
for (uint32_t id : edgeIds) edges.push_back(get(id));
const TopoDS_Shape& input = get(solidId);
return store(validateFilletResult(
    unwrapSingletonSolid(coveEdges(input, edges, radius)), input, \"filletConcave\", false));",
        includes: &[],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "sweep",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("wireId"),
            FacadeParam::ShapeId("spineId"),
            FacadeParam::Int("transitionMode"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
requireSweepWire(get(spineId), \"sweep\", \"spine\");
requireSweepProfile(get(wireId), \"sweep\");
BRepOffsetAPI_MakePipeShell maker(TopoDS::Wire(get(spineId)));
maker.SetTransitionMode(static_cast<BRepBuilderAPI_TransitionMode>(transitionMode));
maker.Add(get(wireId));
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(\"sweep: operation failed\");
}
maker.MakeSolid();
return store(maker.Shape());",
        includes: &[
            "BRepOffsetAPI_MakePipeShell.hxx",
            "BRepBuilderAPI_TransitionMode.hxx",
            "TopoDS.hxx",
        ],
        category: "sweep",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "sweepPipeShell",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("profileId"),
            FacadeParam::ShapeId("spineId"),
            FacadeParam::Bool("freenet"),
            FacadeParam::Bool("smooth"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
requireSweepWire(get(spineId), \"sweepPipeShell\", \"spine\");
requireSweepProfile(get(profileId), \"sweepPipeShell\");
BRepOffsetAPI_MakePipeShell maker(TopoDS::Wire(get(spineId)));
if (freenet) {
    maker.SetMode(true);
}
if (smooth) {
    maker.SetTransitionMode(BRepBuilderAPI_RoundCorner);
}
maker.Add(get(profileId));
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(\"sweepPipeShell: operation failed\");
}
maker.MakeSolid();
return store(maker.Shape());",
        includes: &[
            "BRepOffsetAPI_MakePipeShell.hxx",
            "BRepBuilderAPI_TransitionMode.hxx",
            "TopoDS.hxx",
        ],
        category: "sweep",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "sweepOriented",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("profileId"),
            FacadeParam::ShapeId("spineId"),
            FacadeParam::Int("mode"),
            FacadeParam::Double("upX"),
            FacadeParam::Double("upY"),
            FacadeParam::Double("upZ"),
            FacadeParam::ShapeId("auxSpineId"),
            FacadeParam::Bool("curvilinearEquivalence"),
            FacadeParam::Int("contactMode"),
            FacadeParam::Double("tol3d"),
            FacadeParam::Double("boundTol"),
            FacadeParam::Double("tolAngular"),
        ],
        occt_class: "",
        ctor_args: "",
        // mode 0 = Fixed (corrected Frenet, minimal torsion), 1 = Frenet
        // (follows the principal normal), 2 = FixedUp (constant binormal),
        // 3 = Auxiliary (orientation driven by the auxSpineId guide wire).
        // contactMode maps to BRepFill_TypeOfContact and only applies to
        // Auxiliary. A non-positive tolerance leaves the OCCT default in
        // place; those defaults are absolute (1e-4 / 1e-4 / 1e-2 rad), so
        // large models need them scaled up explicitly.
        setup_code: "\
requireSweepWire(get(spineId), \"sweepOriented\", \"spine\");
requireSweepProfile(get(profileId), \"sweepOriented\");
if (mode == 3)
    requireSweepWire(get(auxSpineId), \"sweepOriented\", \"auxiliary spine\");
BRepOffsetAPI_MakePipeShell maker(TopoDS::Wire(get(spineId)));
switch (mode) {
    case 0:
        maker.SetMode(Standard_False);
        break;
    case 1:
        maker.SetMode(Standard_True);
        break;
    case 2: {
        gp_Dir up(upX, upY, upZ);
        maker.SetMode(up);
        break;
    }
    case 3: {
        BRepFill_TypeOfContact contact;
        switch (contactMode) {
            case 0:
                contact = BRepFill_NoContact;
                break;
            case 1:
                contact = BRepFill_Contact;
                break;
            case 2:
                contact = BRepFill_ContactOnBorder;
                break;
            default:
                throw std::runtime_error(\"sweepOriented: invalid contact mode\");
        }
        maker.SetMode(TopoDS::Wire(get(auxSpineId)), curvilinearEquivalence, contact);
        break;
    }
    case 4:
        maker.SetMode(gp::XOY());
        break;
    default:
        throw std::runtime_error(\"sweepOriented: invalid mode\");
}
if (tol3d > 0.0 || boundTol > 0.0 || tolAngular > 0.0) {
    maker.SetTolerance(tol3d > 0.0 ? tol3d : 1.0e-4,
                       boundTol > 0.0 ? boundTol : 1.0e-4,
                       tolAngular > 0.0 ? tolAngular : 1.0e-2);
}
maker.Add(get(profileId));
maker.Build();
if (!maker.IsDone()) {
    switch (maker.GetStatus()) {
        case BRepBuilderAPI_PlaneNotIntersectGuide:
            throw std::runtime_error(
                \"sweepOriented: a section plane does not intersect the guide wire. The guide \"
                \"must span the whole spine and stay close enough to meet every section.\");
        case BRepBuilderAPI_ImpossibleContact:
            throw std::runtime_error(
                \"sweepOriented: cannot keep the section in contact with the guide wire. The \"
                \"guide must be close enough to the spine to intersect every section.\");
        default:
            throw std::runtime_error(\"sweepOriented: operation failed\");
    }
}
maker.MakeSolid();
return store(maker.Shape());",
        includes: &[
            "BRepOffsetAPI_MakePipeShell.hxx",
            "BRepBuilderAPI_PipeError.hxx",
            "BRepFill_TypeOfContact.hxx",
            "TopoDS.hxx",
            "gp_Dir.hxx",
            "gp.hxx",
        ],
        category: "sweep",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "sweepAdvanced",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("profileId"),
            FacadeParam::ShapeId("spineId"),
            FacadeParam::Int("mode"),
            FacadeParam::Double("upX"),
            FacadeParam::Double("upY"),
            FacadeParam::Double("upZ"),
            FacadeParam::ShapeId("auxSpineId"),
            FacadeParam::Bool("curvilinearEquivalence"),
            FacadeParam::Int("guideContact"),
            FacadeParam::Int("transitionMode"),
            FacadeParam::Bool("withContact"),
            FacadeParam::Bool("withCorrection"),
            FacadeParam::Double("tol3d"),
            FacadeParam::Double("boundTol"),
            FacadeParam::Double("tolAngular"),
        ],
        occt_class: "",
        ctor_args: "",
        // The union of sweepPipeShell and sweepOriented, plus the Add-level
        // profile placement neither of them could express. Those two stay as
        // they are: their Embind arity is load-bearing for callers that bind
        // the raw kernel rather than the TS wrapper.
        //
        // mode matches sweepOriented (0 Fixed, 1 Frenet, 2 FixedUp, 3
        // Auxiliary). guideContact is BRepFill_TypeOfContact on SetMode and
        // governs how the section tracks the guide wire; withContact and
        // withCorrection are Add parameters and govern how the profile sits on
        // the spine. The two are unrelated despite both being "contact".
        //
        // A non-positive tolerance leaves the OCCT default in place; those
        // defaults are absolute (1e-4 / 1e-4 / 1e-2 rad), so large models need
        // them scaled up explicitly.
        setup_code: "\
requireSweepWire(get(spineId), \"sweepAdvanced\", \"spine\");
requireSweepProfile(get(profileId), \"sweepAdvanced\");
if (mode == 3)
    requireSweepWire(get(auxSpineId), \"sweepAdvanced\", \"auxiliary spine\");
BRepOffsetAPI_MakePipeShell maker(TopoDS::Wire(get(spineId)));
switch (mode) {
    case 0:
        maker.SetMode(Standard_False);
        break;
    case 1:
        maker.SetMode(Standard_True);
        break;
    case 2: {
        gp_Dir up(upX, upY, upZ);
        maker.SetMode(up);
        break;
    }
    case 3: {
        BRepFill_TypeOfContact contact;
        switch (guideContact) {
            case 0:
                contact = BRepFill_NoContact;
                break;
            case 1:
                contact = BRepFill_Contact;
                break;
            case 2:
                contact = BRepFill_ContactOnBorder;
                break;
            default:
                throw std::runtime_error(\"sweepAdvanced: invalid contact mode\");
        }
        maker.SetMode(TopoDS::Wire(get(auxSpineId)), curvilinearEquivalence, contact);
        break;
    }
    case 4:
        maker.SetMode(gp::XOY());
        break;
    default:
        throw std::runtime_error(\"sweepAdvanced: invalid mode\");
}
if (transitionMode < 0 || transitionMode > 2) {
    throw std::runtime_error(\"sweepAdvanced: invalid transition mode\");
}
maker.SetTransitionMode(static_cast<BRepBuilderAPI_TransitionMode>(transitionMode));
if (tol3d > 0.0 || boundTol > 0.0 || tolAngular > 0.0) {
    maker.SetTolerance(tol3d > 0.0 ? tol3d : 1.0e-4,
                       boundTol > 0.0 ? boundTol : 1.0e-4,
                       tolAngular > 0.0 ? tolAngular : 1.0e-2);
}
maker.Add(get(profileId), withContact, withCorrection);
maker.Build();
if (!maker.IsDone()) {
    switch (maker.GetStatus()) {
        case BRepBuilderAPI_PlaneNotIntersectGuide:
            throw std::runtime_error(
                \"sweepAdvanced: a section plane does not intersect the guide wire. The guide \"
                \"must span the whole spine and stay close enough to meet every section.\");
        case BRepBuilderAPI_ImpossibleContact:
            throw std::runtime_error(
                \"sweepAdvanced: cannot keep the section in contact with the guide wire. The \"
                \"guide must be close enough to the spine to intersect every section.\");
        default:
            throw std::runtime_error(\"sweepAdvanced: operation failed\");
    }
}
maker.MakeSolid();
return store(maker.Shape());",
        includes: &[
            "BRepOffsetAPI_MakePipeShell.hxx",
            "BRepBuilderAPI_PipeError.hxx",
            "BRepBuilderAPI_TransitionMode.hxx",
            "BRepFill_TypeOfContact.hxx",
            "TopoDS.hxx",
            "gp_Dir.hxx",
            "gp.hxx",
        ],
        category: "sweep",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "sweepFull",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("profileId"),
            FacadeParam::ShapeId("spineId"),
            FacadeParam::Int("mode"),
            FacadeParam::Double("upX"),
            FacadeParam::Double("upY"),
            FacadeParam::Double("upZ"),
            FacadeParam::ShapeId("auxSpineId"),
            FacadeParam::Bool("curvilinearEquivalence"),
            FacadeParam::Int("guideContact"),
            FacadeParam::Int("transitionMode"),
            FacadeParam::Bool("withContact"),
            FacadeParam::Bool("withCorrection"),
            FacadeParam::Double("tol3d"),
            FacadeParam::Double("boundTol"),
            FacadeParam::Double("tolAngular"),
            FacadeParam::ShapeId("supportId"),
            FacadeParam::Int("maxDegree"),
            FacadeParam::Int("maxSegments"),
            FacadeParam::Int("lawKind"),
            FacadeParam::Double("lawLength"),
            FacadeParam::Double("lawEndFactor"),
        ],
        occt_class: "",
        ctor_args: "",
        // Everything sweepAdvanced carries, plus the four MakePipeShell knobs
        // it cannot reach: a spine support surface, the approximation budget,
        // and a homothetic scaling law.
        //
        // sweepAdvanced stays as it is. Its Embind arity is load-bearing —
        // brepjs binds the raw kernel and calls it positionally — so growing
        // it would break every consumer pinned to 4.1.x. New work should call
        // this; the narrower sweep entry points are superseded and are
        // candidates for removal in the next major.
        //
        // supportId, maxDegree, maxSegments and lawKind are all opt-in: 0
        // means "leave OCCT's default in place".
        setup_code: "\
SweepSetup setup;
setup.mode = mode;
setup.upX = upX;
setup.upY = upY;
setup.upZ = upZ;
setup.curvilinearEquivalence = curvilinearEquivalence;
setup.guideContact = guideContact;
setup.transitionMode = transitionMode;
setup.withContact = withContact;
setup.withCorrection = withCorrection;
setup.tol3d = tol3d;
setup.boundTol = boundTol;
setup.tolAngular = tolAngular;
setup.maxDegree = maxDegree;
setup.maxSegments = maxSegments;
setup.lawKind = lawKind;
setup.lawLength = lawLength;
setup.lawEndFactor = lawEndFactor;
if (supportId != 0) {
    setup.support = &get(supportId);
} else if (mode == 3) {
    setup.auxSpine = &get(auxSpineId);
}
requireSweepWire(get(spineId), \"sweepFull\", \"spine\");
requireSweepProfile(get(profileId), \"sweepFull\");
if (setup.auxSpine != nullptr)
    requireSweepWire(*setup.auxSpine, \"sweepFull\", \"auxiliary spine\");
BRepOffsetAPI_MakePipeShell maker(TopoDS::Wire(get(spineId)));
buildSweep(maker, get(profileId), setup, \"sweepFull\");
maker.MakeSolid();
return store(maker.Shape());",
        includes: &[
            "BRepOffsetAPI_MakePipeShell.hxx",
            "BRepBuilderAPI_PipeError.hxx",
            "BRepBuilderAPI_TransitionMode.hxx",
            "BRepFill_TypeOfContact.hxx",
            "Law_Linear.hxx",
            "Law_S.hxx",
            "TopoDS.hxx",
            "gp_Dir.hxx",
        ],
        category: "sweep",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "draftPrism",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("shapeId"),
            FacadeParam::Double("dx"),
            FacadeParam::Double("dy"),
            FacadeParam::Double("dz"),
            FacadeParam::Double("angleDeg"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
// Step 1: Straight extrude
gp_Vec extrudeDir(dx, dy, dz);
BRepPrimAPI_MakePrism prism(get(shapeId), extrudeDir);
prism.Build();
if (!prism.IsDone()) {
    throw std::runtime_error(\"draftPrism: extrusion failed\");
}

double angleRad = angleDeg * M_PI / 180.0;
if (std::abs(angleRad) < 1e-10) {
    // No taper requested — return straight extrusion
    return store(prism.Shape());
}

// Neutral plane: base of the input shape, perpendicular to extrude direction.
// Compute centroid of input shape bounding box as a point on the base plane.
Bnd_Box bbox;
// useTriangulation = false: the neutral plane is placed at the centre of this
// box, so a box that moved because the shape happens to carry a triangulation
// would move the plane and change the drafted result for identical input.
BRepBndLib::Add(get(shapeId), bbox, false);
double xmin, ymin, zmin, xmax, ymax, zmax;
bbox.Get(xmin, ymin, zmin, xmax, ymax, zmax);
gp_Pnt center((xmin + xmax) / 2.0, (ymin + ymax) / 2.0, (zmin + zmax) / 2.0);
gp_Dir pullDir(dx, dy, dz);
gp_Pln neutralPlane(center, pullDir);

// Step 2: Apply draft angle to lateral faces generated by the extrusion
BRepOffsetAPI_DraftAngle drafter(prism.Shape());

// Iterate edges of the input shape; for each edge, MakePrism generates a lateral face
for (TopExp_Explorer ex(get(shapeId), TopAbs_EDGE); ex.More(); ex.Next()) {
    const auto& genList = prism.Generated(ex.Current());
    for (auto it = genList.begin(); it != genList.end(); ++it) {
        if ((*it).ShapeType() == TopAbs_FACE) {
            drafter.Add(TopoDS::Face(*it), pullDir, angleRad, neutralPlane);
        }
    }
}

drafter.Build();
if (!drafter.IsDone()) {
    throw std::runtime_error(\"draftPrism: draft angle application failed\");
}
return store(drafter.Shape());",
        includes: &[
            "Bnd_Box.hxx", "BRepBndLib.hxx",
            "BRepPrimAPI_MakePrism.hxx", "BRepOffsetAPI_DraftAngle.hxx",
            "TopExp_Explorer.hxx", "TopoDS.hxx",
            "gp_Dir.hxx", "gp_Pln.hxx", "gp_Pnt.hxx", "gp_Vec.hxx",
        ],
        category: "modeling",
        return_type: ReturnType::ShapeId,
    },
    // ── Healing ──────────────────────────────────────────────────
    MethodSpec {
        name: "fixShape",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
ShapeFix_Shape fixer(get(id));
fixer.Perform();
return store(fixer.Shape());",
        includes: &["ShapeFix_Shape.hxx"],
        category: "healing",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "unifySameDomain",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
return store(unifyCopy(get(id), {}, nullptr));",
        includes: &[],
        category: "healing",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        // unifySameDomain within the given tolerances: faces whose surfaces are
        // the same within them merge, as the facets of a mesh whose coordinates
        // are rounded do. Zero keeps a tolerance's default.
        name: "unifySameDomainWithin",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("id"),
            FacadeParam::Double("linearTolerance"),
            FacadeParam::Double("angularTolerance"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (!std::isfinite(linearTolerance) || !std::isfinite(angularTolerance) || linearTolerance < 0.0 ||
    angularTolerance < 0.0) {
    throw std::runtime_error(\"unifySameDomainWithin: tolerances must be finite and not negative\");
}
UnifyOptions options;
options.linearTolerance = linearTolerance;
options.angularTolerance = angularTolerance;
const TopoDS_Shape& shape = get(id);
TopoDS_Shape result = unifyCopy(shape, options, nullptr);
// A face merged within the tolerances holds edges and vertices that lie on its
// surface only within them, and the result is not valid until they are
// repaired. The repair works on the merge's own copy; nothing merged leaves
// the input itself, which is not touched.
if (!result.IsSame(shape)) {
    ShapeFix_Shape fixer(result);
    fixer.Perform();
    result = fixer.Shape();
}
return store(result);",
        includes: &["ShapeFix_Shape.hxx", "cmath"],
        category: "healing",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "isValid",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepCheck_Analyzer checker(get(id));
return checker.IsValid();",
        includes: &["BRepCheck_Analyzer.hxx"],
        category: "healing",
        return_type: ReturnType::Bool,
    },
    MethodSpec {
        name: "healSolid",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id"), FacadeParam::Double("tolerance")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
Handle(ShapeFix_Solid) fixer = new ShapeFix_Solid(TopoDS::Solid(get(id)));
fixer->SetPrecision(tolerance);
fixer->Perform();
return store(fixer->Shape());",
        includes: &["ShapeFix_Solid.hxx", "TopoDS.hxx"],
        category: "healing",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "healFace",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id"), FacadeParam::Double("tolerance")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
ShapeFix_Face fixer(TopoDS::Face(get(id)));
fixer.SetPrecision(tolerance);
fixer.Perform();
return store(fixer.Face());",
        includes: &["ShapeFix_Face.hxx", "TopoDS.hxx"],
        category: "healing",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "healWire",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id"), FacadeParam::Double("tolerance")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
ShapeFix_Wire fixer;
fixer.Load(TopoDS::Wire(get(id)));
fixer.SetPrecision(tolerance);
fixer.Perform();
return store(fixer.Wire());",
        includes: &["ShapeFix_Wire.hxx", "TopoDS.hxx"],
        category: "healing",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "fixFaceOrientations",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
ShapeFix_Shape fixer(get(id));
fixer.Perform();
return store(fixer.Shape());",
        includes: &["ShapeFix_Shape.hxx"],
        category: "healing",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "buildCurves3d",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("wireId")],
        occt_class: "",
        ctor_args: "",
        setup_code: "BRepLib::BuildCurves3d(get(wireId));",
        includes: &["BRepLib.hxx"],
        category: "healing",
        return_type: ReturnType::Void,
    },
    MethodSpec {
        name: "fixWireOnFace",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("wireId"),
            FacadeParam::ShapeId("faceId"),
            FacadeParam::Double("tolerance"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
ShapeFix_Wire fixer(TopoDS::Wire(get(wireId)), TopoDS::Face(get(faceId)), tolerance);
fixer.FixEdgeCurves();
return store(fixer.Wire());",
        includes: &["ShapeFix_Wire.hxx", "TopoDS.hxx"],
        category: "healing",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "removeDegenerateEdges",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
ShapeFix_Shape fixer(get(id));
fixer.Perform();
return store(fixer.Shape());",
        includes: &["ShapeFix_Shape.hxx"],
        category: "healing",
        return_type: ReturnType::ShapeId,
    },
    // ── IO ──────────────────────────────────────────────────────────
    MethodSpec {
        name: "importStep",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::String("data")],
        occt_class: "",
        ctor_args: "",
        setup_code: "return store(readStep(data));",
        includes: &[],
        category: "io",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "exportStep",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        // writeStep (kernel.cpp) seeds the DirectFaces shape-processing flags a
        // prior XCAF export clears; see stepShapeProcessFlags there.
        setup_code: "\
return writeStep(get(id), StepWriteOptions{}, \"exportStep\");",
        includes: &[],
        category: "io",
        return_type: ReturnType::String,
    },
    // exportStep with the file's length unit chosen per call (\"mm\", \"inch\", ...;
    // see stepLengthUnit in kernel.cpp). Shapes stay in millimeters; OCCT scales
    // them into the unit as it writes, without touching the global
    // write.step.unit static.
    MethodSpec {
        name: "exportStepWithUnit",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id"), FacadeParam::String("unit")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
StepWriteOptions options;
options.unit = stepLengthUnit(unit, \"exportStepWithUnit\");
return writeStep(get(id), options, \"exportStepWithUnit\");",
        includes: &[],
        category: "io",
        return_type: ReturnType::String,
    },
    // exportStep with the file's length unit and application protocol ("AP203",
    // "AP214" or "AP242") chosen per call, both case-insensitive; an empty string
    // keeps the default (millimeters, AP214). Like the unit, the protocol never
    // touches the global write.step.schema static.
    MethodSpec {
        name: "exportStepWithOptions",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("id"),
            FacadeParam::String("unit"),
            FacadeParam::String("schema"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
return writeStep(get(id), stepWriteOptions(unit, schema, \"exportStepWithOptions\"),
                 \"exportStepWithOptions\");",
        includes: &[],
        category: "io",
        return_type: ReturnType::String,
    },
    MethodSpec {
        name: "exportStl",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("id"), FacadeParam::Double("linearDeflection"),
            FacadeParam::Bool("ascii"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(id);
triangulate(shape, linearDeflection, 0.5, false, \"exportStl\");

StlAPI_Writer writer;
writer.ASCIIMode() = ascii;

std::ostringstream oss(std::ios::binary);
if (!writer.Write(shape, oss)) {
    throw std::runtime_error(\"exportStl: write failed\");
}
return oss.str();",
        includes: &["StlAPI_Writer.hxx"],
        category: "io",
        return_type: ReturnType::String,
    },
    MethodSpec {
        name: "importStl",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::String("data")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
// Empty data means the caller already wrote /tmp/import.stl through the Embind FS.
TopoDS_Shape shape;
if (data.empty()) {
    StlAPI_Reader reader;
    if (!reader.Read(shape, \"/tmp/import.stl\")) {
        throw std::runtime_error(\"importStl: failed to read STL data\");
    }
} else {
    shape = readStl(data);
}

if (shape.IsNull()) {
    throw std::runtime_error(\"importStl: no shape produced from STL data\");
}

return store(shape);",
        includes: &["StlAPI_Reader.hxx"],
        category: "io",
        return_type: ReturnType::ShapeId,
    },
    // Binary STL is raw bytes. exportStl's std::string return reaches JS
    // through Embind's UTF-8 decode and the crate through String::from_utf8,
    // so every byte >= 0x80 was mangled (#305); these cross as bytes instead.
    MethodSpec {
        name: "exportStlBinary",
        kind: MethodKind::CustomBodyRaw,
        params: &[FacadeParam::ShapeId("id"), FacadeParam::Double("linearDeflection")],
        occt_class: "",
        ctor_args: "",
        setup_code: "return exportStl(id, linearDeflection, false);",
        includes: &[],
        category: "io",
        return_type: ReturnType::Bytes,
    },
    MethodSpec {
        name: "importStlBinary",
        kind: MethodKind::CustomBodyRaw,
        params: &[FacadeParam::Bytes("data")],
        occt_class: "",
        ctor_args: "",
        setup_code: "return importStl(data);",
        includes: &[],
        category: "io",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "toBREP",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
std::ostringstream oss(std::ios::binary);
oss << std::setprecision(17);
BRepTools::Write(get(id), oss);
return oss.str();",
        includes: &["BRepTools.hxx"],
        category: "io",
        return_type: ReturnType::String,
    },
    MethodSpec {
        name: "fromBREP",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::String("data")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
std::istringstream iss(data, std::ios::binary);
TopoDS_Shape shape;
BRep_Builder builder;
Message_ProgressRange progress;
BRepTools::Read(shape, iss, builder, progress);
if (shape.IsNull()) {
    throw std::runtime_error(\"fromBREP: failed to read shape\");
}
return store(shape);",
        includes: &["BRepTools.hxx", "BRep_Builder.hxx", "Message_ProgressRange.hxx"],
        category: "io",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "exportBrepBinary",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        // Hands the bytes over through Emscripten's virtual FS, so it is
        // Embind-only ("vfs"); toBREPBinary returns them directly.
        setup_code: "\
std::string path = \"/tmp/export.brep.bin\";
BinTools::Write(get(id), path.c_str());
return path;",
        includes: &["BinTools.hxx"],
        category: "vfs",
        return_type: ReturnType::String,
    },
    MethodSpec {
        name: "importBrepBinary",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::String("path")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
TopoDS_Shape shape;
BinTools::Read(shape, path.c_str());
if (shape.IsNull()) {
    throw std::runtime_error(\"importBrepBinary: failed to read shape\");
}
return store(shape);",
        includes: &["BinTools.hxx"],
        category: "vfs",
        return_type: ReturnType::ShapeId,
    },
    MethodSpec {
        name: "toBREPBinary",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
std::ostringstream oss(std::ios::binary);
BinTools::Write(get(id), oss, true, false, BinTools_FormatVersion_CURRENT);
return oss.str();",
        includes: &["BinTools.hxx"],
        category: "io",
        return_type: ReturnType::Bytes,
    },
    MethodSpec {
        name: "fromBREPBinary",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::Bytes("data")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
std::istringstream iss(data, std::ios::binary);
TopoDS_Shape shape;
BinTools::Read(shape, iss);
if (shape.IsNull()) {
    throw std::runtime_error(\"fromBREPBinary: failed to read shape\");
}
return store(shape);",
        includes: &["BinTools.hxx"],
        category: "io",
        return_type: ReturnType::ShapeId,
    },
    // ── Evolution ──────────────────────────────────────────────────
    MethodSpec {
        name: "extrudeWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("shapeId"),
            FacadeParam::Double("dx"), FacadeParam::Double("dy"), FacadeParam::Double("dz"),
            FacadeParam::VectorInt("inputFaceHashes"), FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(shapeId);
BRepPrimAPI_MakePrism maker(shape, gp_Vec(dx, dy, dz));
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(\"extrudeWithHistory: construction failed\");
}
BatchScope batch(*this, 1);
const TopoDS_Shape result = normalizeSolidOrientation(maker.Shape());
uint32_t resultId = batch.add(result);
EvolutionData evo = buildEvolution(maker, resultId, get(resultId), {shape}, inputFaceHashes, hashUpperBound);
appendSweepCaps(evo, maker, result, hashUpperBound);
batch.take();
return evo;",
        includes: &["BRepPrimAPI_MakePrism.hxx", "gp_Vec.hxx", "TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx"],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "revolveWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("shapeId"),
            FacadeParam::Double("px"), FacadeParam::Double("py"), FacadeParam::Double("pz"),
            FacadeParam::Double("dx"), FacadeParam::Double("dy"), FacadeParam::Double("dz"),
            FacadeParam::Double("angleRad"),
            FacadeParam::VectorInt("inputFaceHashes"), FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(shapeId);
BRepPrimAPI_MakeRevol maker(shape, gp_Ax1(gp_Pnt(px, py, pz), gp_Dir(dx, dy, dz)), angleRad);
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(\"revolveWithHistory: construction failed\");
}
BatchScope batch(*this, 1);
const TopoDS_Shape result = normalizeSolidOrientation(maker.Shape());
uint32_t resultId = batch.add(result);
RevolHistory history(maker, result);
EvolutionData evo = buildEvolution(history, resultId, get(resultId), {shape}, inputFaceHashes, hashUpperBound);
appendSweepCaps(evo, maker, result, hashUpperBound);
batch.take();
return evo;",
        includes: &[
            "BRepBuilderAPI_MakeShape.hxx", "BRepPrimAPI_MakeRevol.hxx", "BRepSweep_Revol.hxx",
            "gp_Ax1.hxx", "gp_Dir.hxx", "gp_Pnt.hxx", "TopExp_Explorer.hxx",
            "TopTools_ShapeMapHasher.hxx",
        ],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "pipeWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("profileId"), FacadeParam::ShapeId("spineId"),
            FacadeParam::VectorInt("inputFaceHashes"), FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& profile = get(profileId);
const auto& spine = get(spineId);
requireSweepWire(get(spineId), \"pipeWithHistory\", \"spine\");
requireSweepProfile(get(profileId), \"pipeWithHistory\");
BRepOffsetAPI_MakePipe maker(TopoDS::Wire(spine), profile);
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(\"pipeWithHistory: operation failed\");
}
BatchScope batch(*this, 1);
const TopoDS_Shape result = maker.Shape();
uint32_t resultId = batch.add(result);
PipeHistory history(maker, spine);
EvolutionData evo = buildEvolution(history, resultId, get(resultId), {profile}, inputFaceHashes, hashUpperBound);
appendSweepCaps(evo, maker, result, hashUpperBound);
appendSpineGenerated(evo, spine, profile, result, hashUpperBound,
    [&maker](const TopoDS_Shape& spineEdge, const TopoDS_Shape& profileEdge) {
        std::vector<TopoDS_Shape> faces;
        const TopoDS_Shape face = maker.Generated(spineEdge, profileEdge);
        if (!face.IsNull()) {
            faces.push_back(face);
        }
        return faces;
    });
batch.take();
return evo;",
        includes: &[
            "BRepBuilderAPI_MakeShape.hxx", "BRepOffsetAPI_MakePipe.hxx", "TopoDS.hxx",
            "TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx",
        ],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "sweepWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("profileId"), FacadeParam::ShapeId("spineId"),
            FacadeParam::Uint32("auxSpineId"), FacadeParam::Uint32("supportId"),
            FacadeParam::VectorDouble("options"),
            FacadeParam::VectorInt("inputFaceHashes"), FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        // sweepFull's controls packed into one vector: spread out they would
        // pass wasmtime's 16 scalars and leave the crate without this method.
        setup_code: "\
if (!options.empty() && options.size() != 17) {
    throw std::runtime_error(\"sweepWithHistory: options must be empty or hold 17 values\");
}
// Raw callers can pass anything, and casting NaN or an out-of-range value to int is undefined.
auto wholeOption = [&options](size_t i) {
    const double value = options[i];
    if (!(value >= -2147483648.0 && value <= 2147483647.0) || value != std::floor(value)) {
        throw std::runtime_error(\"sweepWithHistory: option \" + std::to_string(i)
                                 + \" must be a whole number\");
    }
    return static_cast<int>(value);
};
SweepSetup setup;
if (!options.empty()) {
    setup.mode = wholeOption(0);
    setup.upX = options[1];
    setup.upY = options[2];
    setup.upZ = options[3];
    setup.curvilinearEquivalence = options[4] != 0.0;
    setup.guideContact = wholeOption(5);
    setup.transitionMode = wholeOption(6);
    setup.withContact = options[7] != 0.0;
    setup.withCorrection = options[8] != 0.0;
    setup.tol3d = options[9];
    setup.boundTol = options[10];
    setup.tolAngular = options[11];
    setup.maxDegree = wholeOption(12);
    setup.maxSegments = wholeOption(13);
    setup.lawKind = wholeOption(14);
    setup.lawLength = options[15];
    setup.lawEndFactor = options[16];
}
requireFinite(\"sweepWithHistory\", \"options\", options);
if (supportId != 0) {
    setup.support = &get(supportId);
} else if (setup.mode == 3) {
    setup.auxSpine = &get(auxSpineId);
}
const auto& profile = get(profileId);
const auto& spine = get(spineId);
requireSweepWire(get(spineId), \"sweepWithHistory\", \"spine\");
requireSweepProfile(get(profileId), \"sweepWithHistory\");
if (setup.auxSpine != nullptr)
    requireSweepWire(*setup.auxSpine, \"sweepWithHistory\", \"auxiliary spine\");
BRepOffsetAPI_MakePipeShell maker(TopoDS::Wire(spine));
buildSweep(maker, profile, setup, \"sweepWithHistory\");
maker.MakeSolid();
BatchScope batch(*this, 1);
const TopoDS_Shape result = maker.Shape();
uint32_t resultId = batch.add(result);
EvolutionData evo = buildEvolution(maker, resultId, get(resultId), {profile}, inputFaceHashes, hashUpperBound);
appendSweepCaps(evo, maker, result, hashUpperBound);
// BRepFill_PipeShell binds a spine edge to the faces swept along it as well as a
// profile edge to the faces it swept, so a pair's faces are the ones in both lists.
// Generated answers through one list it reuses, hence the copies.
appendSpineGenerated(evo, spine, profile, result, hashUpperBound,
    [&maker](const TopoDS_Shape& spineEdge, const TopoDS_Shape& profileEdge) {
        std::vector<TopoDS_Shape> faces;
        const auto alongSpine = maker.Generated(spineEdge);
        const auto fromProfile = maker.Generated(profileEdge);
        for (auto s = alongSpine.begin(); s != alongSpine.end(); ++s) {
            for (auto p = fromProfile.begin(); p != fromProfile.end(); ++p) {
                if (s->IsSame(*p)) {
                    faces.push_back(*s);
                    break;
                }
            }
        }
        return faces;
    });
batch.take();
return evo;",
        includes: &[
            "BRepOffsetAPI_MakePipeShell.hxx",
            "BRepBuilderAPI_PipeError.hxx",
            "BRepBuilderAPI_TransitionMode.hxx",
            "BRepFill_TypeOfContact.hxx",
            "Law_Linear.hxx",
            "Law_S.hxx",
            "TopoDS.hxx",
            "gp_Dir.hxx",
            "TopExp_Explorer.hxx",
            "TopTools_ShapeMapHasher.hxx",
            "cmath",
        ],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "loftWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::VectorShapeIds("wireIds"),
            FacadeParam::Bool("isSolid"), FacadeParam::Bool("ruled"),
            FacadeParam::Uint32("startVertexId"), FacadeParam::Uint32("endVertexId"),
            FacadeParam::VectorInt("inputFaceHashes"), FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
BRepOffsetAPI_ThruSections maker(isSolid, ruled);
if (startVertexId != 0) {
    maker.AddVertex(TopoDS::Vertex(get(startVertexId)));
}
std::vector<TopoDS_Shape> wires;
for (uint32_t wid : wireIds) wires.push_back(get(wid));
addLoftSections(maker, wires);
if (endVertexId != 0) {
    maker.AddVertex(TopoDS::Vertex(get(endVertexId)));
}
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(\"loftWithHistory: operation failed\");
}
BatchScope batch(*this, 1);
StraightenedLoft straight(maker);
const TopoDS_Shape result = straight.Shape();
EvolutionData evo;
evo.resultId = batch.add(result);
std::unordered_set<int> tracked(inputFaceHashes.begin(), inputFaceHashes.end());
TopologyIndex positions(result);
// A closed loft's first wire is reported once.
std::unordered_set<uint32_t> seen;
for (uint32_t wid : wireIds) {
    if (seen.insert(wid).second) appendEvolution(evo, straight, get(wid), positions, tracked, hashUpperBound);
}
appendSweepCaps(evo, straight, result, hashUpperBound);
batch.take();
return evo;",
        includes: &["BRepOffsetAPI_ThruSections.hxx", "TopoDS.hxx", "TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx"],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "unifySameDomainWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("id"),
            FacadeParam::VectorInt("inputFaceHashes"), FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(id);
Handle(BRepTools_History) history;
const TopoDS_Shape result = unifyCopy(shape, {}, &history);
BatchScope batch(*this, 1);
uint32_t resultId = batch.add(result);
HistoryMaker maker(history);
EvolutionData evo = buildEvolution(maker, resultId, get(resultId), {shape}, inputFaceHashes, hashUpperBound);
batch.take();
return evo;",
        includes: &[
            "BRepBuilderAPI_MakeShape.hxx", "BRepTools_History.hxx", "TopExp_Explorer.hxx",
            "TopTools_ShapeMapHasher.hxx",
        ],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "transformWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("id"), FacadeParam::VectorDouble("matrix"),
            FacadeParam::VectorInt("inputFaceHashes"), FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (matrix.size() != 12) {
    throw std::runtime_error(\"transformWithHistory: matrix must have 12 elements (3x4)\");
}
const auto& shape = get(id);
gp_Trsf trsf;
trsf.SetValues(matrix[0], matrix[1], matrix[2], matrix[3], matrix[4], matrix[5], matrix[6],
               matrix[7], matrix[8], matrix[9], matrix[10], matrix[11]);
BRepBuilderAPI_Transform maker(shape, trsf, true);
BatchScope batch(*this, 1);
uint32_t resultId = batch.add(maker.Shape());
EvolutionData evo = buildEvolution(maker, resultId, get(resultId), {shape}, inputFaceHashes, hashUpperBound);
batch.take();
return evo;",
        includes: &["BRepBuilderAPI_Transform.hxx", "gp_Trsf.hxx", "TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx"],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "translateWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("id"),
            FacadeParam::Double("dx"), FacadeParam::Double("dy"), FacadeParam::Double("dz"),
            FacadeParam::VectorInt("inputFaceHashes"), FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(id);
gp_Trsf trsf;
trsf.SetTranslation(gp_Vec(dx, dy, dz));
BRepBuilderAPI_Transform maker(shape, trsf, true);
uint32_t resultId = store(maker.Shape());
return buildEvolution(maker, resultId, get(resultId), {shape}, inputFaceHashes, hashUpperBound);",
        includes: &["BRepBuilderAPI_Transform.hxx", "gp_Trsf.hxx", "gp_Vec.hxx", "TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx"],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "fuseWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("a"), FacadeParam::ShapeId("b"),
            FacadeParam::VectorInt("inputFaceHashes"), FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shapeA = get(a);
const auto& shapeB = get(b);
OnCopies<BRepAlgoAPI_Fuse> op;
buildBoolean(op, shapeA, shapeB);
if (!op.IsDone() || op.HasErrors()) {
    throw std::runtime_error(\"fuseWithHistory: operation failed\");
}
uint32_t resultId = store(op.Shape());

EvolutionData evo = buildEvolution(op, resultId, get(resultId), {shapeA, shapeB}, inputFaceHashes,
                                   hashUpperBound);
return evo;",
        includes: &["BRepAlgoAPI_Fuse.hxx", "TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx"],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "cutWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("a"), FacadeParam::ShapeId("b"),
            FacadeParam::VectorInt("inputFaceHashes"), FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shapeA = get(a);
const auto& shapeB = get(b);
OnCopies<BRepAlgoAPI_Cut> op;
buildBoolean(op, shapeA, shapeB);
if (!op.IsDone() || op.HasErrors()) {
    throw std::runtime_error(\"cutWithHistory: operation failed\");
}
uint32_t resultId = store(op.Shape());

EvolutionData evo = buildEvolution(op, resultId, get(resultId), {shapeA, shapeB}, inputFaceHashes,
                                   hashUpperBound);
return evo;",
        includes: &["BRepAlgoAPI_Cut.hxx", "TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx"],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "filletWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("solidId"), FacadeParam::VectorShapeIds("edgeIds"),
            FacadeParam::Double("radius"),
            FacadeParam::VectorInt("inputFaceHashes"), FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& solid = get(solidId);
std::vector<TopoDS_Edge> edges;
edges.reserve(edgeIds.size());
for (uint32_t eid : edgeIds) {
    edges.push_back(TopoDS::Edge(get(eid)));
}
const FilletBuild built = buildFillet(solid, edgeIds, edges, {radius}, {}, \"filletWithHistory\", false);
BatchScope result(*this, 1);
uint32_t resultId = result.add(built.shape);
EvolutionData evo = filletEvolution(*built.maker, built.base, solid, resultId, get(resultId), inputFaceHashes, hashUpperBound);
result.take();
return evo;",
        includes: &["BRepFilletAPI_MakeFillet.hxx", "TopoDS.hxx", "TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx"],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "rotateWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("id"),
            FacadeParam::Double("px"), FacadeParam::Double("py"), FacadeParam::Double("pz"),
            FacadeParam::Double("dx"), FacadeParam::Double("dy"), FacadeParam::Double("dz"),
            FacadeParam::Double("angle"),
            FacadeParam::VectorInt("inputFaceHashes"), FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(id);
gp_Trsf trsf;
trsf.SetRotation(gp_Ax1(gp_Pnt(px, py, pz), gp_Dir(dx, dy, dz)), angle);
BRepBuilderAPI_Transform maker(shape, trsf, true);
uint32_t resultId = store(maker.Shape());
return buildEvolution(maker, resultId, get(resultId), {shape}, inputFaceHashes, hashUpperBound);",
        includes: &["BRepBuilderAPI_Transform.hxx", "gp_Trsf.hxx", "gp_Ax1.hxx", "gp_Pnt.hxx", "gp_Dir.hxx", "TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx"],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "mirrorWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("id"),
            FacadeParam::Double("px"), FacadeParam::Double("py"), FacadeParam::Double("pz"),
            FacadeParam::Double("nx"), FacadeParam::Double("ny"), FacadeParam::Double("nz"),
            FacadeParam::VectorInt("inputFaceHashes"), FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(id);
gp_Trsf trsf;
trsf.SetMirror(gp_Ax2(gp_Pnt(px, py, pz), gp_Dir(nx, ny, nz)));
BRepBuilderAPI_Transform maker(shape, trsf, true);
uint32_t resultId = store(maker.Shape());
return buildEvolution(maker, resultId, get(resultId), {shape}, inputFaceHashes, hashUpperBound);",
        includes: &["BRepBuilderAPI_Transform.hxx", "gp_Trsf.hxx", "gp_Ax2.hxx", "gp_Pnt.hxx", "gp_Dir.hxx", "TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx"],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "scaleWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("id"),
            FacadeParam::Double("cx"), FacadeParam::Double("cy"), FacadeParam::Double("cz"),
            FacadeParam::Double("factor"),
            FacadeParam::VectorInt("inputFaceHashes"), FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(id);
gp_Trsf trsf;
trsf.SetScale(gp_Pnt(cx, cy, cz), factor);
BRepBuilderAPI_Transform maker(shape, trsf, true);
uint32_t resultId = store(maker.Shape());
return buildEvolution(maker, resultId, get(resultId), {shape}, inputFaceHashes, hashUpperBound);",
        includes: &["BRepBuilderAPI_Transform.hxx", "gp_Trsf.hxx", "gp_Pnt.hxx", "TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx"],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "intersectWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("a"), FacadeParam::ShapeId("b"),
            FacadeParam::VectorInt("inputFaceHashes"), FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shapeA = get(a);
const auto& shapeB = get(b);
OnCopies<BRepAlgoAPI_Common> op;
buildBoolean(op, shapeA, shapeB);
if (!op.IsDone() || op.HasErrors()) {
    throw std::runtime_error(\"intersectWithHistory: operation failed\");
}
uint32_t resultId = store(op.Shape());
EvolutionData evo = buildEvolution(op, resultId, get(resultId), {shapeA, shapeB}, inputFaceHashes,
                                   hashUpperBound);
return evo;",
        includes: &["BRepAlgoAPI_Common.hxx", "TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx"],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "chamferWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("solidId"), FacadeParam::VectorShapeIds("edgeIds"),
            FacadeParam::Double("distance"),
            FacadeParam::VectorInt("inputFaceHashes"), FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& solid = get(solidId);
BRepFilletAPI_MakeChamfer maker(solid);
std::vector<TopoDS_Edge> edges;
edges.reserve(edgeIds.size());
for (uint32_t eid : edgeIds) {
    edges.push_back(TopoDS::Edge(get(eid)));
    maker.Add(distance, edges.back());
}
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(chamferFailure(solid, distance, edgeIds, edges, \"chamferWithHistory\"));
}
BatchScope result(*this, 1);
uint32_t resultId = result.add(validateFilletResult(unwrapSingletonSolid(maker.Shape()), get(solidId), \"chamferWithHistory\", false));
EvolutionData evo = buildEvolution(maker, resultId, get(resultId), {solid}, inputFaceHashes, hashUpperBound);
result.take();
return evo;",
        includes: &["BRepFilletAPI_MakeChamfer.hxx", "TopoDS.hxx", "TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx"],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "filletRadiiWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("solidId"),
            FacadeParam::VectorShapeIds("edgeIds"),
            FacadeParam::VectorDouble("startRadii"),
            FacadeParam::VectorDouble("endRadii"),
            FacadeParam::VectorInt("inputFaceHashes"),
            FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (edgeIds.empty()) {
    throw std::runtime_error(\"filletRadiiWithHistory: no edges given\");
}
if (startRadii.size() != edgeIds.size() || endRadii.size() != edgeIds.size()) {
    throw std::runtime_error(\"filletRadiiWithHistory: startRadii and endRadii need one entry per edge\");
}
const auto& solid = get(solidId);
std::vector<TopoDS_Edge> edges;
edges.reserve(edgeIds.size());
for (uint32_t eid : edgeIds) {
    edges.push_back(TopoDS::Edge(get(eid)));
}
const FilletBuild built = buildFillet(solid, edgeIds, edges, startRadii, endRadii, \"filletRadiiWithHistory\", false);
BatchScope result(*this, 1);
uint32_t resultId = result.add(built.shape);
EvolutionData evo = filletEvolution(*built.maker, built.base, solid, resultId, get(resultId), inputFaceHashes, hashUpperBound);
result.take();
return evo;",
        includes: &["BRepFilletAPI_MakeFillet.hxx", "TopoDS.hxx", "TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx"],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "chamferDistancesWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("solidId"),
            FacadeParam::VectorShapeIds("edgeIds"),
            FacadeParam::VectorDouble("distances1"),
            FacadeParam::VectorDouble("distances2"),
            FacadeParam::VectorShapeIds("referenceFaceIds"),
            FacadeParam::VectorInt("inputFaceHashes"),
            FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& solid = get(solidId);
const std::vector<ChamferEdge> specs =
    chamferEdges(solid, edgeIds, referenceFaceIds, distances1, distances2, false,
                 \"chamferDistancesWithHistory\", [this](uint32_t id) -> const TopoDS_Shape& { return get(id); });
BRepFilletAPI_MakeChamfer maker(solid);
for (const ChamferEdge& edge : specs) {
    addChamferEdge(maker, edge);
}
checkChamferContours(solid, maker, edgeIds, specs, \"chamferDistancesWithHistory\");
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(
        chamferEdgesFailure(solid, edgeIds, specs, \"chamferDistancesWithHistory\"));
}
BatchScope result(*this, 1);
uint32_t resultId = result.add(validateFilletResult(unwrapSingletonSolid(maker.Shape()), get(solidId), \"chamferDistancesWithHistory\", false));
EvolutionData evo = buildEvolution(maker, resultId, get(resultId), {solid}, inputFaceHashes, hashUpperBound);
result.take();
return evo;",
        includes: &["BRepFilletAPI_MakeChamfer.hxx", "TopoDS.hxx", "TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx"],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "chamferDistAnglesWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("solidId"),
            FacadeParam::VectorShapeIds("edgeIds"),
            FacadeParam::VectorDouble("distances"),
            FacadeParam::VectorDouble("anglesDeg"),
            FacadeParam::VectorShapeIds("referenceFaceIds"),
            FacadeParam::VectorInt("inputFaceHashes"),
            FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
std::vector<double> anglesRad(anglesDeg.size());
for (size_t i = 0; i < anglesDeg.size(); ++i) {
    anglesRad[i] = anglesDeg[i] * M_PI / 180.0;
}
const auto& solid = get(solidId);
const std::vector<ChamferEdge> specs =
    chamferEdges(solid, edgeIds, referenceFaceIds, distances, anglesRad, true,
                 \"chamferDistAnglesWithHistory\", [this](uint32_t id) -> const TopoDS_Shape& { return get(id); });
BRepFilletAPI_MakeChamfer maker(solid);
for (const ChamferEdge& edge : specs) {
    addChamferEdge(maker, edge);
}
checkChamferContours(solid, maker, edgeIds, specs, \"chamferDistAnglesWithHistory\");
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(
        chamferEdgesFailure(solid, edgeIds, specs, \"chamferDistAnglesWithHistory\"));
}
BatchScope result(*this, 1);
uint32_t resultId = result.add(validateFilletResult(unwrapSingletonSolid(maker.Shape()), get(solidId), \"chamferDistAnglesWithHistory\", false));
EvolutionData evo = buildEvolution(maker, resultId, get(resultId), {solid}, inputFaceHashes, hashUpperBound);
result.take();
return evo;",
        includes: &["BRepFilletAPI_MakeChamfer.hxx", "TopoDS.hxx", "TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx"],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    // draftFaces with face history. At 17 WASI scalars it is over wasmtime's
    // ceiling, so it ships in the npm build only.
    MethodSpec {
        name: "draftFacesWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("shapeId"),
            FacadeParam::VectorShapeIds("faceIds"),
            FacadeParam::VectorDouble("anglesRad"),
            FacadeParam::Double("dx"),
            FacadeParam::Double("dy"),
            FacadeParam::Double("dz"),
            FacadeParam::Double("px"),
            FacadeParam::Double("py"),
            FacadeParam::Double("pz"),
            FacadeParam::Double("nx"),
            FacadeParam::Double("ny"),
            FacadeParam::Double("nz"),
            FacadeParam::VectorInt("inputFaceHashes"),
            FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
if (faceIds.empty()) {
    throw std::runtime_error(\"draftFacesWithHistory: no faces given\");
}
if (anglesRad.size() != faceIds.size()) {
    throw std::runtime_error(\"draftFacesWithHistory: anglesRad needs one entry per face\");
}
// gp_Dir's own zero-length check is compiled out of OCCT release builds.
if (gp_Vec(dx, dy, dz).Magnitude() <= gp::Resolution()) {
    throw std::runtime_error(\"draftFacesWithHistory: the pull direction is zero\");
}
if (gp_Vec(nx, ny, nz).Magnitude() <= gp::Resolution()) {
    throw std::runtime_error(\"draftFacesWithHistory: the neutral plane normal is zero\");
}
const auto& shape = get(shapeId);
NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher> shapeFaces;
TopExp::MapShapes(shape, TopAbs_FACE, shapeFaces);
const gp_Dir pull(dx, dy, dz);
const gp_Pln neutralPlane(gp_Pnt(px, py, pz), gp_Dir(nx, ny, nz));
BRepOffsetAPI_DraftAngle maker(shape);
for (size_t i = 0; i < faceIds.size(); ++i) {
    const TopoDS_Shape& face = get(faceIds[i]);
    // DraftAngle silently skips a face that is not on the shape, such as one
    // taken from the shape before an earlier draft.
    if (!shapeFaces.Contains(face)) {
        throw std::runtime_error(\"draftFacesWithHistory: face \" + std::to_string(faceIds[i]) +
                                 \" is not on the shape\");
    }
    if (!std::isfinite(anglesRad[i]) || std::abs(anglesRad[i]) >= M_PI / 2) {
        throw std::runtime_error(\"draftFacesWithHistory: draft angles must lie strictly between -90 and 90 degrees\");
    }
    addDraftFace(maker, shape, face, faceIds[i], pull, anglesRad[i], neutralPlane, \"draftFacesWithHistory\");
}
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(\"draftFacesWithHistory: operation failed\");
}
BatchScope result(*this, 1);
uint32_t resultId = result.add(maker.Shape());
EvolutionData evo = buildEvolution(maker, resultId, get(resultId), {shape}, inputFaceHashes, hashUpperBound);
result.take();
return evo;",
        includes: &["BRepOffsetAPI_DraftAngle.hxx", "NCollection_IndexedMap.hxx", "TopExp.hxx", "TopTools_ShapeMapHasher.hxx", "TopoDS.hxx", "gp.hxx", "gp_Dir.hxx", "gp_Pln.hxx", "gp_Pnt.hxx", "gp_Vec.hxx", "TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx"],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "shellWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("solidId"), FacadeParam::VectorShapeIds("faceIds"),
            FacadeParam::Double("thickness"), FacadeParam::Double("tolerance"),
            FacadeParam::VectorInt("inputFaceHashes"), FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        // Mirror `shell`: negate offset so positive `thickness` hollows
        // inward (preserves bounds) instead of thickening outward.
        setup_code: "\
const auto& solid = get(solidId);
NCollection_List<TopoDS_Shape> facesToRemove;
for (uint32_t fid : faceIds) {
    facesToRemove.Append(get(fid));
}
BRepOffsetAPI_MakeThickSolid maker;
buildThickSolid(maker, soleMember(solid), facesToRemove, thickness, tolerance, GeomAbs_Arc,
                \"shellWithHistory\");
BatchScope result(*this, 1);
uint32_t resultId =
    result.add(normalizeSolidOrientation(requireInwardResult(
        requireShape(maker.Shape(), \"shellWithHistory\"), soleMember(solid), thickness, \"shellWithHistory\")));
EvolutionData evo = buildEvolution(maker, resultId, get(resultId), {solid}, inputFaceHashes, hashUpperBound);
result.take();
return evo;",
        includes: &["BRepOffsetAPI_MakeThickSolid.hxx", "NCollection_List.hxx", "TopoDS.hxx", "TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx"],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "offsetWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("solidId"), FacadeParam::Double("distance"),
            FacadeParam::Double("tolerance"),
            FacadeParam::VectorInt("inputFaceHashes"), FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const TopoDS_Shape solid = soleMember(get(solidId));
BRepOffsetAPI_MakeOffsetShape maker;
maker.PerformByJoin(solid, distance, tolerance);
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(\"offsetWithHistory: operation failed\");
}
BatchScope result(*this, 1);
uint32_t resultId = result.add(requireInwardResult(requireShape(maker.Shape(), \"offsetWithHistory\"), solid, -distance, \"offsetWithHistory\"));
EvolutionData evo = buildEvolution(maker, resultId, get(resultId), {get(solidId)}, inputFaceHashes,
                                   hashUpperBound);
result.take();
return evo;",
        includes: &["BRepOffsetAPI_MakeOffsetShape.hxx", "TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx"],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    // `shellWithHistory` / `offsetWithHistory` with a caller-chosen join type,
    // appended as the last parameter like `shellWithJoin` / `offsetWithJoin`.
    MethodSpec {
        name: "shellWithHistoryAndJoin",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("solidId"), FacadeParam::VectorShapeIds("faceIds"),
            FacadeParam::Double("thickness"), FacadeParam::Double("tolerance"),
            FacadeParam::VectorInt("inputFaceHashes"), FacadeParam::Int("hashUpperBound"),
            FacadeParam::Int("joinType"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const GeomAbs_JoinType jt = solidJoinType(joinType, \"shellWithHistoryAndJoin\");
const auto& solid = get(solidId);
NCollection_List<TopoDS_Shape> facesToRemove;
for (uint32_t fid : faceIds) {
    facesToRemove.Append(get(fid));
}
BRepOffsetAPI_MakeThickSolid maker;
buildThickSolid(maker, soleMember(solid), facesToRemove, thickness, tolerance, jt,
                \"shellWithHistoryAndJoin\");
BatchScope result(*this, 1);
uint32_t resultId =
    result.add(normalizeSolidOrientation(requireInwardResult(
        requireShape(maker.Shape(), \"shellWithHistoryAndJoin\"), soleMember(solid), thickness, \"shellWithHistoryAndJoin\")));
EvolutionData evo = buildEvolution(maker, resultId, get(resultId), {solid}, inputFaceHashes, hashUpperBound);
result.take();
return evo;",
        includes: &[
            "BRepOffsetAPI_MakeThickSolid.hxx", "NCollection_List.hxx", "BRepOffset_Mode.hxx",
            "TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx",
        ],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "offsetWithHistoryAndJoin",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("solidId"), FacadeParam::Double("distance"),
            FacadeParam::Double("tolerance"),
            FacadeParam::VectorInt("inputFaceHashes"), FacadeParam::Int("hashUpperBound"),
            FacadeParam::Int("joinType"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const GeomAbs_JoinType jt = solidJoinType(joinType, \"offsetWithHistoryAndJoin\");
const TopoDS_Shape solid = soleMember(get(solidId));
BRepOffsetAPI_MakeOffsetShape maker;
maker.PerformByJoin(solid, distance, tolerance, BRepOffset_Skin, Standard_False,
                    Standard_False, jt);
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(\"offsetWithHistoryAndJoin: operation failed\");
}
BatchScope result(*this, 1);
uint32_t resultId = result.add(requireInwardResult(requireShape(maker.Shape(), \"offsetWithHistoryAndJoin\"), solid, -distance, \"offsetWithHistoryAndJoin\"));
EvolutionData evo = buildEvolution(maker, resultId, get(resultId), {get(solidId)}, inputFaceHashes,
                                   hashUpperBound);
result.take();
return evo;",
        includes: &[
            "BRepOffsetAPI_MakeOffsetShape.hxx", "BRepOffset_Mode.hxx", "TopExp_Explorer.hxx",
            "TopTools_ShapeMapHasher.hxx",
        ],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "offsetFacesWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("solidId"), FacadeParam::VectorShapeIds("faceIds"),
            FacadeParam::VectorDouble("distances"), FacadeParam::Double("others"),
            FacadeParam::Double("tolerance"),
            FacadeParam::VectorInt("inputFaceHashes"), FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
std::vector<TopoDS_Shape> faces;
faces.reserve(faceIds.size());
for (uint32_t fid : faceIds) {
    faces.push_back(get(fid));
}
FaceOffset maker(soleMember(get(solidId)), faceIds, faces, distances, others, tolerance,
                 \"offsetFacesWithHistory\");
BatchScope result(*this, 1);
uint32_t resultId = result.add(maker.Shape());
EvolutionData evo = buildEvolution(maker, resultId, get(resultId), {get(solidId)}, inputFaceHashes,
                                   hashUpperBound);
result.take();
return evo;",
        includes: &["TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx"],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "stretchWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("shapeId"),
            FacadeParam::Double("ox"), FacadeParam::Double("oy"), FacadeParam::Double("oz"),
            FacadeParam::Double("nx"), FacadeParam::Double("ny"), FacadeParam::Double("nz"),
            FacadeParam::Double("distance"),
            FacadeParam::VectorInt("inputFaceHashes"), FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
Stretch maker(get(shapeId), gp_Pnt(ox, oy, oz), gp_Vec(nx, ny, nz), distance,
              \"stretchWithHistory\");
BatchScope result(*this, 1);
uint32_t resultId = result.add(maker.Shape());
EvolutionData evo = buildEvolution(maker, resultId, get(resultId), {get(shapeId)}, inputFaceHashes,
                                   hashUpperBound);
result.take();
return evo;",
        includes: &["TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx"],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "stretchFaceWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("shapeId"), FacadeParam::ShapeId("faceId"),
            FacadeParam::Double("distance"),
            FacadeParam::VectorInt("inputFaceHashes"), FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
Stretch maker(get(shapeId), get(faceId), faceId, distance, \"stretchFaceWithHistory\");
BatchScope result(*this, 1);
uint32_t resultId = result.add(maker.Shape());
EvolutionData evo = buildEvolution(maker, resultId, get(resultId), {get(shapeId)}, inputFaceHashes,
                                   hashUpperBound);
result.take();
return evo;",
        includes: &["TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx"],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    MethodSpec {
        name: "thickenWithHistory",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("shapeId"), FacadeParam::Double("thickness"),
            FacadeParam::Double("tolerance"),
            FacadeParam::VectorInt("inputFaceHashes"), FacadeParam::Int("hashUpperBound"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const TopoDS_Shape shape = soleMember(get(shapeId));

// For faces/shells: use BRepOffset_MakeOffset (MakeThickSolid only works for solid
// hollowing)
if (shape.ShapeType() == TopAbs_FACE || shape.ShapeType() == TopAbs_SHELL) {
    BRepOffset_MakeOffset offsetMaker;
    offsetMaker.Initialize(shape, thickness, tolerance, BRepOffset_Skin, false, false,
                           GeomAbs_Arc, true);
    offsetMaker.MakeOffsetShape();
    if (!offsetMaker.IsDone()) {
        throw std::runtime_error(\"thickenWithHistory: offset operation failed\");
    }
    uint32_t resultId = store(requireShape(offsetMaker.Shape(), \"thickenWithHistory\"));
    // No evolution tracking for BRepOffset_MakeOffset (different API)
    EvolutionData result{};
    result.resultId = resultId;
    return result;
}

NCollection_List<TopoDS_Shape> emptyList;
BRepOffsetAPI_MakeThickSolid maker;
maker.MakeThickSolidByJoin(shape, emptyList, thickness, tolerance);
maker.Build();
if (!maker.IsDone()) {
    throw std::runtime_error(\"thickenWithHistory: operation failed\");
}
BatchScope result(*this, 1);
uint32_t resultId = result.add(normalizeSolidOrientation(requireInwardResult(
    requireShape(maker.Shape(), \"thickenWithHistory\"), shape, -thickness, \"thickenWithHistory\")));
EvolutionData evo = buildEvolution(maker, resultId, get(resultId), {get(shapeId)},
                                   inputFaceHashes, hashUpperBound);
result.take();
return evo;",
        includes: &[
            "BRepOffset_MakeOffset.hxx", "BRepOffset_Mode.hxx",
            "BRepOffsetAPI_MakeThickSolid.hxx", "NCollection_List.hxx",
            "GeomAbs_JoinType.hxx", "TopExp_Explorer.hxx", "TopTools_ShapeMapHasher.hxx",
        ],
        category: "evolution",
        return_type: ReturnType::EvolutionData,
    },
    // ── Tessellate ──────────────────────────────────────────────────
    MethodSpec {
        name: "tessellate",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("id"),
            FacadeParam::Double("linearDeflection"),
            FacadeParam::Double("angularDeflection"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "return buildMeshData(id, linearDeflection, angularDeflection, false);",
        includes: &[],
        category: "tessellate",
        return_type: ReturnType::MeshData,
    },
    MethodSpec {
        name: "tessellateRelative",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("id"),
            FacadeParam::Double("linearDeflection"),
            FacadeParam::Double("angularDeflection"),
        ],
        occt_class: "",
        ctor_args: "",
        // Scale-independent meshing: linearDeflection is interpreted relative to
        // each edge's length (OCCT isRelative).
        setup_code: "return buildMeshData(id, linearDeflection, angularDeflection, true);",
        includes: &[],
        category: "tessellate",
        return_type: ReturnType::MeshData,
    },
    MethodSpec {
        name: "meshShape",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("id"),
            FacadeParam::Double("linearDeflection"),
            FacadeParam::Double("angularDeflection"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "return tessellate(id, linearDeflection, angularDeflection);",
        includes: &[],
        category: "tessellate",
        return_type: ReturnType::MeshData,
    },
    MethodSpec {
        name: "meshBatch",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::VectorShapeIds("ids"),
            FacadeParam::Double("linearDeflection"),
            FacadeParam::Double("angularDeflection"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
requireDeflections(linearDeflection, angularDeflection, \"meshBatch\");

// Cache entry: triangulation handle + metadata from first pass
struct FaceCache {
    Handle(Poly_Triangulation) tri;
    gp_Trsf trsf;
    TopoDS_Face face;
};

struct ShapeMesh {
    int posStart, posCount, idxStart, idxCount;
};
std::vector<ShapeMesh> shapeMeshes;
shapeMeshes.reserve(ids.size());
std::vector<FaceCache> faceCache;

int totalNodes = 0;
int totalTris = 0;

// First pass: mesh all shapes, cache face data, count totals
for (uint32_t id : ids) {
    const auto& shape = get(id);
    triangulate(shape, linearDeflection, angularDeflection, false, \"meshBatch\");

    int shapeNodes = 0;
    int shapeTris = 0;
    for (TopExp_Explorer ex(shape, TopAbs_FACE); ex.More(); ex.Next()) {
        const auto& face = TopoDS::Face(ex.Current());
        TopLoc_Location loc;
        auto tri = BRep_Tool::Triangulation(face, loc);
        if (tri.IsNull())
            continue;
        shapeNodes += tri->NbNodes();
        shapeTris += tri->NbTriangles();
        faceCache.push_back({tri, loc.Transformation(), face});
    }
    shapeMeshes.push_back({totalNodes * 3, shapeNodes * 3, totalTris * 3, shapeTris * 3});
    totalNodes += shapeNodes;
    totalTris += shapeTris;
}

// Allocate
MeshBatchData result;
result.positionCount = totalNodes * 3;
result.normalCount = totalNodes * 3;
result.indexCount = totalTris * 3;
result.shapeCount = static_cast<int>(ids.size());

result.positions = static_cast<float*>(std::malloc(result.positionCount * sizeof(float)));
result.normals = static_cast<float*>(std::malloc(result.normalCount * sizeof(float)));
result.indices = static_cast<uint32_t*>(std::malloc(result.indexCount * sizeof(uint32_t)));
result.shapeOffsets =
    static_cast<int32_t*>(std::malloc(result.shapeCount * 4 * sizeof(int32_t)));

if ((!result.positions && result.positionCount > 0) ||
    (!result.normals && result.normalCount > 0) ||
    (!result.indices && result.indexCount > 0) ||
    (!result.shapeOffsets && result.shapeCount > 0)) {
    throw std::runtime_error(\"meshBatch: memory allocation failed\");
}

// Second pass: extract geometry from cached face data
int vertexOffset = 0;
int triOffset = 0;

for (const auto& fc : faceCache) {
    const auto& tri = fc.tri;
    const auto& trsf = fc.trsf;
    bool identityTrsf = (trsf.Form() == gp_Identity);
    int nbNodes = tri->NbNodes();
    int nbTri = tri->NbTriangles();

    if (identityTrsf) {
        for (int i = 1; i <= nbNodes; i++) {
            const gp_Pnt& p = tri->Node(i);
            int base = (vertexOffset + i - 1) * 3;
            result.positions[base + 0] = static_cast<float>(p.X());
            result.positions[base + 1] = static_cast<float>(p.Y());
            result.positions[base + 2] = static_cast<float>(p.Z());
        }
    } else {
        for (int i = 1; i <= nbNodes; i++) {
            gp_Pnt p = tri->Node(i).Transformed(trsf);
            int base = (vertexOffset + i - 1) * 3;
            result.positions[base + 0] = static_cast<float>(p.X());
            result.positions[base + 1] = static_cast<float>(p.Y());
            result.positions[base + 2] = static_cast<float>(p.Z());
        }
    }

    // Triangulation normals are surface normals: ComputeNormals ignores the
    // face orientation, and the Poly_Triangulation is shared by every face
    // using this surface, so the flip must happen here, not in the cache.
    bool isReversed = (fc.face.Orientation() == TopAbs_REVERSED);
    if (!tri->HasNormals()) {
        BRepLib_ToolTriangulatedShape::ComputeNormals(fc.face, tri);
    }
    bool hasNormals = tri->HasNormals();
    for (int i = 1; i <= nbNodes; i++) {
        gp_Dir d(0, 0, 1);
        if (hasNormals) {
            NCollection_Vec3<float> nv;
            tri->Normal(i, nv);
            if (nv.x() != 0.0f || nv.y() != 0.0f || nv.z() != 0.0f) {
                d = gp_Dir(nv.x(), nv.y(), nv.z());
            }
        }
        if (isReversed) {
            d.Reverse();
        }
        if (!identityTrsf) {
            d = d.Transformed(trsf);
        }
        int base = (vertexOffset + i - 1) * 3;
        result.normals[base + 0] = static_cast<float>(d.X());
        result.normals[base + 1] = static_cast<float>(d.Y());
        result.normals[base + 2] = static_cast<float>(d.Z());
    }

    for (int t = 1; t <= nbTri; t++) {
        const auto& triangle = tri->Triangle(t);
        int n1 = triangle.Value(1);
        int n2 = triangle.Value(2);
        int n3 = triangle.Value(3);
        if (isReversed)
            std::swap(n1, n2);
        result.indices[triOffset + 0] = static_cast<uint32_t>(n1 - 1 + vertexOffset);
        result.indices[triOffset + 1] = static_cast<uint32_t>(n2 - 1 + vertexOffset);
        result.indices[triOffset + 2] = static_cast<uint32_t>(n3 - 1 + vertexOffset);
        triOffset += 3;
    }

    vertexOffset += nbNodes;
}

// Write per-shape offsets
for (size_t si = 0; si < ids.size(); si++) {
    int oi = static_cast<int>(si) * 4;
    result.shapeOffsets[oi + 0] = shapeMeshes[si].posStart;
    result.shapeOffsets[oi + 1] = shapeMeshes[si].posCount;
    result.shapeOffsets[oi + 2] = shapeMeshes[si].idxStart;
    result.shapeOffsets[oi + 3] = shapeMeshes[si].idxCount;
}

return result;",
        includes: &[
            "BRepLib_ToolTriangulatedShape.hxx", "BRep_Tool.hxx", "NCollection_Vec3.hxx",
            "Poly_Triangulation.hxx",
            "TopAbs_Orientation.hxx", "TopExp_Explorer.hxx", "TopLoc_Location.hxx",
            "TopoDS.hxx", "TopoDS_Face.hxx",
            "gp_Dir.hxx", "gp_Pnt.hxx",
        ],
        category: "tessellate",
        return_type: ReturnType::MeshBatchData,
    },
    MethodSpec {
        name: "wireframe",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("id"),
            FacadeParam::Double("deflection"),
            FacadeParam::Int("source"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(id);
// source 0 samples the analytic curve; 1 reads the polygon BRepMesh stored
// on the edge so the polyline shares vertices with the face mesh, following
// StdPrs_WFShape::addEdges: PolygonOnTriangulation, then Polygon3D, then the
// analytic sampler for edges that were never meshed.
const bool fromTriangulation = source == 1;

struct EdgeSample {
    std::vector<gp_Pnt> pts;
    int hash;
    int position;
};
std::vector<EdgeSample> edgeSamples;
int totalPoints = 0;

auto appendNodes = [](std::vector<gp_Pnt>& pts, const TopLoc_Location& loc, int lower,
                      int upper, auto&& nodeAt) {
    const gp_Trsf& trsf = loc.Transformation();
    const bool identity = loc.IsIdentity();
    pts.reserve(pts.size() + static_cast<size_t>(upper - lower + 1));
    for (int i = lower; i <= upper; i++) {
        gp_Pnt p = nodeAt(i);
        pts.push_back(identity ? p : p.Transformed(trsf));
    }
};

// Walk the index map itself, so `ei - 1` is the position of an edge, skipped
// edges included.
TopologyIndex scratch(shape);
const TopologyIndex::Map& edgeMap = topologyFor(id, scratch).of(TopAbs_EDGE);
for (int ei = 1; ei <= edgeMap.Extent(); ei++) {
    const TopoDS_Edge& edge = TopoDS::Edge(edgeMap.FindKey(ei));
    if (BRep_Tool::Degenerated(edge)) {
        continue;
    }
    EdgeSample es;
    bool sampled = false;
    if (fromTriangulation) {
        TopLoc_Location loc;
        Handle(Poly_Triangulation) tri;
        Handle(Poly_PolygonOnTriangulation) onTri;
        BRep_Tool::PolygonOnTriangulation(edge, onTri, tri, loc);
        if (!onTri.IsNull() && !tri.IsNull()) {
            const auto& nodes = onTri->Nodes();
            appendNodes(es.pts, loc, nodes.Lower(), nodes.Upper(),
                        [&](int i) { return tri->Node(nodes.Value(i)); });
            sampled = true;
        } else {
            Handle(Poly_Polygon3D) poly3d = BRep_Tool::Polygon3D(edge, loc);
            if (!poly3d.IsNull()) {
                const auto& nodes = poly3d->Nodes();
                appendNodes(es.pts, loc, nodes.Lower(), nodes.Upper(),
                            [&](int i) { return nodes.Value(i); });
                sampled = true;
            }
        }
    }
    if (!sampled) {
        if (!BRep_Tool::IsGeometric(edge)) {
            continue;
        }
        BRepAdaptor_Curve curve(edge);
        // GCPnts_TangentialDeflection takes (curve, angular, curvature): the
        // caller's deflection is the chord error, capped at 0.5 rad per step.
        GCPnts_TangentialDeflection sampler(curve, 0.5, deflection);
        es.pts.reserve(static_cast<size_t>(sampler.NbPoints()));
        for (int i = 1; i <= sampler.NbPoints(); i++) {
            es.pts.push_back(sampler.Value(i));
        }
    }
    if (es.pts.empty()) {
        continue;
    }
    es.hash = static_cast<int>(TopTools_ShapeMapHasher{}(edge) % 2147483647);
    es.position = ei - 1;
    totalPoints += static_cast<int>(es.pts.size());
    edgeSamples.push_back(std::move(es));
}

EdgeData result;
result.pointCount = totalPoints * 3;
result.points = static_cast<float*>(std::malloc(result.pointCount * sizeof(float)));
int numEdges = static_cast<int>(edgeSamples.size());
result.edgeGroupCount = numEdges * 3;
result.edgeGroups =
    static_cast<int32_t*>(std::malloc(result.edgeGroupCount * sizeof(int32_t)));
result.edgeGroupsIndexedCount = numEdges;
result.edgeGroupsIndexed =
    static_cast<int32_t*>(std::malloc(result.edgeGroupsIndexedCount * sizeof(int32_t)));
if ((!result.points && result.pointCount > 0) ||
    (!result.edgeGroups && result.edgeGroupCount > 0) ||
    (!result.edgeGroupsIndexed && result.edgeGroupsIndexedCount > 0)) {
    throw std::runtime_error(\"wireframe: allocation failed\");
}

int offset = 0;
int edgeIdx = 0;
for (const auto& es : edgeSamples) {
    int edgeStart = offset;
    for (const auto& p : es.pts) {
        result.points[offset + 0] = static_cast<float>(p.X());
        result.points[offset + 1] = static_cast<float>(p.Y());
        result.points[offset + 2] = static_cast<float>(p.Z());
        offset += 3;
    }
    result.edgeGroups[edgeIdx * 3] = edgeStart;
    result.edgeGroups[edgeIdx * 3 + 1] = offset - edgeStart;
    result.edgeGroups[edgeIdx * 3 + 2] = es.hash;
    result.edgeGroupsIndexed[edgeIdx] = es.position;
    edgeIdx++;
}

return result;",
        includes: &[
            "BRepAdaptor_Curve.hxx", "BRep_Tool.hxx", "GCPnts_TangentialDeflection.hxx",
            "NCollection_IndexedMap.hxx", "Poly_Polygon3D.hxx",
            "Poly_PolygonOnTriangulation.hxx", "Poly_Triangulation.hxx", "TopExp.hxx",
            "TopLoc_Location.hxx", "TopTools_ShapeMapHasher.hxx", "TopoDS.hxx",
            "TopoDS_Edge.hxx", "gp_Pnt.hxx", "gp_Trsf.hxx",
        ],
        category: "tessellate",
        return_type: ReturnType::EdgeData,
    },
    // ── Projection ──────────────────────────────────────────────────
    MethodSpec {
        name: "projectEdges",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::ShapeId("shapeId"),
            FacadeParam::Double("ox"), FacadeParam::Double("oy"), FacadeParam::Double("oz"),
            FacadeParam::Double("dx"), FacadeParam::Double("dy"), FacadeParam::Double("dz"),
            FacadeParam::Double("xx"), FacadeParam::Double("xy"), FacadeParam::Double("xz"),
            FacadeParam::Bool("hasXAxis"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const auto& shape = get(shapeId);

Handle(HLRBRep_Algo) hlr = new HLRBRep_Algo();
hlr->Add(shape, 0);

gp_Pnt origin(ox, oy, oz);
gp_Dir dir(dx, dy, dz);

gp_Ax2 ax2 = hasXAxis ? gp_Ax2(origin, dir, gp_Dir(xx, xy, xz)) : gp_Ax2(origin, dir);

HLRAlgo_Projector projector(ax2);
hlr->Projector(projector);
hlr->Update();
hlr->Hide();

HLRBRep_HLRToShape hlrShapes(hlr);

ProjectionData result{};

auto storeIfNotNull = [this](const TopoDS_Shape& s) -> uint32_t {
    if (s.IsNull())
        return 0;
    BRepLib::BuildCurves3d(s);
    return store(s);
};

result.visibleOutline = storeIfNotNull(hlrShapes.OutLineVCompound());
result.visibleSmooth = storeIfNotNull(hlrShapes.Rg1LineVCompound());
result.visibleSharp = storeIfNotNull(hlrShapes.VCompound());
result.hiddenOutline = storeIfNotNull(hlrShapes.OutLineHCompound());
result.hiddenSmooth = storeIfNotNull(hlrShapes.Rg1LineHCompound());
result.hiddenSharp = storeIfNotNull(hlrShapes.HCompound());

return result;",
        includes: &[
            "BRepLib.hxx", "HLRAlgo_Projector.hxx", "HLRBRep_Algo.hxx",
            "HLRBRep_HLRToShape.hxx", "gp_Ax2.hxx", "gp_Dir.hxx", "gp_Pnt.hxx",
        ],
        category: "projection",
        return_type: ReturnType::ProjectionData,
    },
    // ── Kernel (arena management) ──────────────────────────────────
    MethodSpec {
        name: "release",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::ShapeId("id")],
        occt_class: "",
        ctor_args: "",
        setup_code: "arena_.erase(id);",
        includes: &[],
        category: "kernel",
        return_type: ReturnType::Void,
    },
    MethodSpec {
        name: "releaseAll",
        kind: MethodKind::CustomBody,
        params: &[],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
arena_.clear();
nextId_ = 1;",
        includes: &[],
        category: "kernel",
        return_type: ReturnType::Void,
    },
    MethodSpec {
        name: "checkpoint",
        kind: MethodKind::CustomBody,
        params: &[],
        occt_class: "",
        ctor_args: "",
        // The next id to be handed out is the high-water mark: every id
        // allocated after this call is >= the returned value.
        setup_code: "return nextId_;",
        includes: &[],
        category: "kernel",
        return_type: ReturnType::Uint32,
    },
    MethodSpec {
        name: "releaseSince",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::Uint32("mark")],
        occt_class: "",
        ctor_args: "",
        // Release every id allocated at or after `mark` (a value from a prior
        // checkpoint()). nextId_ is left untouched so subsequent allocations
        // keep climbing -- reusing freed ids would alias live handles a caller
        // promoted past the mark.
        setup_code: "\
for (auto it = arena_.begin(); it != arena_.end();) {
    if (it->first >= mark) {
        it = arena_.erase(it);
    } else {
        ++it;
    }
}",
        includes: &[],
        category: "kernel",
        return_type: ReturnType::Void,
    },
    MethodSpec {
        name: "getShapeCount",
        kind: MethodKind::CustomBody,
        params: &[],
        occt_class: "",
        ctor_args: "",
        setup_code: "return static_cast<uint32_t>(arena_.size());",
        includes: &[],
        category: "kernel",
        return_type: ReturnType::Uint32,
    },
    MethodSpec {
        name: "topologyIndexCount",
        kind: MethodKind::CustomBody,
        params: &[],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
uint32_t count = 0;
for (const auto& entry : arena_) {
    if (entry.second.topology) {
        count++;
    }
}
return count;",
        includes: &[],
        category: "testing",
        return_type: ReturnType::Uint32,
    },
    MethodSpec {
        name: "makeNullShape",
        kind: MethodKind::CustomBody,
        params: &[],
        occt_class: "",
        ctor_args: "",
        setup_code: "return store(TopoDS_Shape());",
        includes: &[],
        category: "kernel",
        return_type: ReturnType::ShapeId,
    },
    // ── XCAF (assembly/color/glTF support) ─────────────────────────
    MethodSpec {
        name: "xcafNewDocument",
        kind: MethodKind::CustomBody,
        params: &[],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
Handle(TDocStd_Application) app = getXCAFApp();
Handle(TDocStd_Document) doc;
app->NewDocument(\"BinXCAF\", doc);
uint32_t id = ++nextXcafId_; // pre-increment; default init may be 0 in WASM
xcafDocs_[id] = XCAFDocRecord{doc, {}, {}, 1};
return id;",
        includes: &[
            "TDocStd_Application.hxx", "TDocStd_Document.hxx",
        ],
        category: "xcaf",
        return_type: ReturnType::DocId,
    },
    MethodSpec {
        name: "xcafClose",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::DocId("docId")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
auto it = xcafDocs_.find(docId);
if (it == xcafDocs_.end()) {
    throw std::runtime_error(\"xcafClose: invalid document ID\");
}
try {
    Handle(TDocStd_Application) app = getXCAFApp();
    app->Close(it->second.doc);
} catch (...) {
    // Close can fail if doc is already closed — ignore
}
xcafDocs_.erase(it);",
        includes: &[
            "TDocStd_Application.hxx", "TDocStd_Document.hxx",
        ],
        category: "xcaf",
        return_type: ReturnType::Void,
    },
    MethodSpec {
        name: "xcafAddShape",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::DocId("docId"), FacadeParam::ShapeId("shapeId")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
auto it = xcafDocs_.find(docId);
if (it == xcafDocs_.end())
    throw std::runtime_error(\"xcafAddShape: invalid document ID\");

Handle(XCAFDoc_ShapeTool) shapeTool =
    XCAFDoc_DocumentTool::ShapeTool(it->second.doc->Main());
// makeAssembly=false: add the shape as a single part. With the default (true),
// a COMPOUND -- e.g. the single-solid compound a boolean cut/fuse returns -- is
// auto-decomposed into an assembly, so a color set on this (assembly) label is
// never emitted as a STYLED_ITEM for the underlying solid. Treating a root shape
// as one part keeps per-label colors attached to its geometry.
xcafUpdateBeforeAddShape(*shapeTool, it->second.staleAssemblies, get(shapeId));
const TopoDS_Shape shape = xcafStandIn(*shapeTool, it->second.soleWrappers, get(shapeId));
TDF_Label label = shapeTool->AddShape(shape, Standard_False);

int facadeId = registerLabel(it->second, label);
return facadeId;",
        includes: &[
            "XCAFDoc_ShapeTool.hxx", "XCAFDoc_DocumentTool.hxx",
            "TDF_Label.hxx",
        ],
        category: "xcaf",
        return_type: ReturnType::Int,
    },
    MethodSpec {
        name: "xcafAddAssembly",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::DocId("docId"), FacadeParam::ShapeId("shapeId")],
        occt_class: "",
        ctor_args: "",
        // makeAssembly=true decomposes a compound into an assembly label whose
        // children are components, each a placed reference to a prototype label
        // holding one top-level child of the compound. This is the structure
        // STEP importers produce and the only one the STEP writer emits as an
        // assembly.
        setup_code: "\
auto it = xcafDocs_.find(docId);
if (it == xcafDocs_.end())
    throw std::runtime_error(\"xcafAddAssembly: invalid document ID\");

const TopoDS_Shape& shape = get(shapeId);
if (shape.ShapeType() != TopAbs_COMPOUND)
    throw std::runtime_error(\"xcafAddAssembly: shape must be a compound\");

Handle(XCAFDoc_ShapeTool) shapeTool =
    XCAFDoc_DocumentTool::ShapeTool(it->second.doc->Main());
xcafUpdateBeforeAddShape(*shapeTool, it->second.staleAssemblies, shape);
TDF_Label label =
    xcafAddAsAssembly(*shapeTool, xcafStandIn(*shapeTool, it->second.soleWrappers, shape));

int facadeId = registerLabel(it->second, label);
return facadeId;",
        includes: &["XCAFDoc_ShapeTool.hxx", "XCAFDoc_DocumentTool.hxx", "TDF_Label.hxx", "TopAbs_ShapeEnum.hxx"],
        category: "xcaf",
        return_type: ReturnType::Int,
    },
    MethodSpec {
        name: "xcafAddComponent",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::DocId("docId"),
            FacadeParam::Int("parentLabelId"),
            FacadeParam::ShapeId("shapeId"),
            FacadeParam::Double("tx"),
            FacadeParam::Double("ty"),
            FacadeParam::Double("tz"),
            FacadeParam::Double("rx"),
            FacadeParam::Double("ry"),
            FacadeParam::Double("rz"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
auto it = xcafDocs_.find(docId);
if (it == xcafDocs_.end())
    throw std::runtime_error(\"xcafAddComponent: invalid document ID\");

Handle(XCAFDoc_ShapeTool) shapeTool =
    XCAFDoc_DocumentTool::ShapeTool(it->second.doc->Main());

TDF_Label parentLabel = lookupLabel(it->second.labelRegistry, parentLabelId);
const TopoDS_Shape& child = get(shapeId);
if (shapeTool->IsReference(parentLabel))
    throw std::runtime_error(\"xcafAddComponent: parent must be a part or an assembly, not a component\");
// A sub-shape label sits under its part. Components added to it are lost, and the
// cycle check cannot see which part it belongs to.
if (!shapeTool->IsTopLevel(parentLabel))
    throw std::runtime_error(\"xcafAddComponent: parent must be a part or an assembly, not a sub-shape\");
if (child.IsNull())
    throw std::runtime_error(\"xcafAddComponent: the child shape is null\");
xcafUpdateBeforeAddShape(*shapeTool, it->second.staleAssemblies, child);
const TopoDS_Shape placed = xcafSoleMember(*shapeTool, child);

// A part that takes a first child becomes an assembly that still places its geometry.
const TopoDS_Shape own = xcafGeometryToMove(parentLabel);
// Refused before anything changes, so the document stays as it was.
if (xcafShapeHolds(*shapeTool, placed, parentLabel, !own.IsNull()))
    throw std::runtime_error(\"xcafAddComponent: an assembly cannot contain itself\");
if (!own.IsNull())
    movePartGeometry(it->second, parentLabel, own);

// Build location transform (Euler angles in radians)
gp_Trsf trsf;
if (std::abs(rx) > 1e-12 || std::abs(ry) > 1e-12 || std::abs(rz) > 1e-12) {
    gp_Trsf rotX, rotY, rotZ;
    rotX.SetRotation(gp_Ax1(gp_Pnt(0, 0, 0), gp_Dir(1, 0, 0)), rx);
    rotY.SetRotation(gp_Ax1(gp_Pnt(0, 0, 0), gp_Dir(0, 1, 0)), ry);
    rotZ.SetRotation(gp_Ax1(gp_Pnt(0, 0, 0), gp_Dir(0, 0, 1)), rz);
    trsf = rotZ * rotY * rotX;
}
trsf.SetTranslationPart(gp_Vec(tx, ty, tz));
TopLoc_Location loc(trsf);

// First add the shape as a standalone label, then add as component with location
TDF_Label shapeLabel = xcafAddAsAssembly(*shapeTool, placed);
TDF_Label compLabel = shapeTool->AddComponent(parentLabel, shapeLabel, loc);
if (compLabel.IsNull())
    throw std::runtime_error(\"xcafAddComponent: parent must be a part or an assembly, not a component\");
xcafMarkStale(it->second.staleAssemblies, parentLabel);
if (!placed.IsPartner(child))
    it->second.soleWrappers.Add(child.Located(TopLoc_Location()));

int facadeId = registerLabel(it->second, compLabel);
return facadeId;",
        includes: &[
            "XCAFDoc_ShapeTool.hxx", "XCAFDoc_DocumentTool.hxx", "TDF_Label.hxx",
            "TopLoc_Location.hxx", "gp_Ax1.hxx", "gp_Dir.hxx", "gp_Pnt.hxx",
            "gp_Trsf.hxx", "gp_Vec.hxx",
        ],
        category: "xcaf",
        return_type: ReturnType::Int,
    },
    // Places a part or assembly the document already holds. The 3x4 matrix is twelve
    // scalars because the TypeScript XCAF wrapper holds only the raw kernel, which
    // cannot make a vector.
    MethodSpec {
        name: "xcafAddReference",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::DocId("docId"),
            FacadeParam::Int("parentLabelId"),
            FacadeParam::Int("prototypeLabelId"),
            FacadeParam::Double("m00"),
            FacadeParam::Double("m01"),
            FacadeParam::Double("m02"),
            FacadeParam::Double("m03"),
            FacadeParam::Double("m10"),
            FacadeParam::Double("m11"),
            FacadeParam::Double("m12"),
            FacadeParam::Double("m13"),
            FacadeParam::Double("m20"),
            FacadeParam::Double("m21"),
            FacadeParam::Double("m22"),
            FacadeParam::Double("m23"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
auto it = xcafDocs_.find(docId);
if (it == xcafDocs_.end())
    throw std::runtime_error(\"xcafAddReference: invalid document ID\");

Handle(XCAFDoc_ShapeTool) shapeTool =
    XCAFDoc_DocumentTool::ShapeTool(it->second.doc->Main());

const TDF_Label parentLabel = lookupLabel(it->second.labelRegistry, parentLabelId);
const TDF_Label prototype = lookupLabel(it->second.labelRegistry, prototypeLabelId);
if (shapeTool->IsReference(parentLabel))
    throw std::runtime_error(\"xcafAddReference: parent must be a part or an assembly, not a component or a located root\");
if (!shapeTool->IsTopLevel(parentLabel))
    throw std::runtime_error(\"xcafAddReference: parent must be a part or an assembly, not a sub-shape\");
// A reference at the top level is no component: it is the root that AddShape makes for a
// located shape, and it places like any other root.
if (shapeTool->IsReference(prototype) && !shapeTool->IsTopLevel(prototype))
    throw std::runtime_error(\"xcafAddReference: prototype must be a part or an assembly, not a component\");
if (!shapeTool->IsTopLevel(prototype))
    throw std::runtime_error(\"xcafAddReference: prototype must be a part or an assembly, not a sub-shape\");
if (xcafContains(prototype, parentLabel))
    throw std::runtime_error(\"xcafAddReference: an assembly cannot contain itself\");
const TopLoc_Location placement(xcafRigidPlacement(
    {m00, m01, m02, m03, m10, m11, m12, m13, m20, m21, m22, m23}, \"xcafAddReference\"));

// Every refusal is above, so a refused call leaves the document as it was.
const TopoDS_Shape own = xcafGeometryToMove(parentLabel);
if (!own.IsNull())
    movePartGeometry(it->second, parentLabel, own);
const TDF_Label component = shapeTool->AddComponent(parentLabel, prototype, placement);
if (component.IsNull())
    throw std::runtime_error(\"xcafAddReference: parent must be a part or an assembly\");
xcafMarkStale(it->second.staleAssemblies, parentLabel);
return registerLabel(it->second, component);",
        includes: &[
            "XCAFDoc_ShapeTool.hxx", "XCAFDoc_DocumentTool.hxx", "TDF_Label.hxx",
            "TopLoc_Location.hxx",
        ],
        category: "xcaf",
        return_type: ReturnType::Int,
    },
    // Declares the unit the document's shapes are in. It scales nothing: the STEP and
    // glTF writers read it and convert from it. Only a call sets the attribute, so a
    // document that never declares a unit writes what it always did.
    MethodSpec {
        name: "xcafSetLengthUnit",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::DocId("docId"), FacadeParam::String("unit")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
auto it = xcafDocs_.find(docId);
if (it == xcafDocs_.end())
    throw std::runtime_error(\"xcafSetLengthUnit: invalid document ID\");
const UnitsMethods_LengthUnit lengthUnit = stepLengthUnit(unit, \"xcafSetLengthUnit\");
XCAFDoc_DocumentTool::SetLengthUnit(it->second.doc, 1.0, lengthUnit);
it->second.lengthUnit = lengthUnit;",
        includes: &["XCAFDoc_DocumentTool.hxx", "UnitsMethods_LengthUnit.hxx"],
        category: "xcaf",
        return_type: ReturnType::Void,
    },
    MethodSpec {
        name: "xcafSetColor",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::DocId("docId"),
            FacadeParam::Int("labelId"),
            FacadeParam::Double("r"),
            FacadeParam::Double("g"),
            FacadeParam::Double("b"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
auto it = xcafDocs_.find(docId);
if (it == xcafDocs_.end())
    throw std::runtime_error(\"xcafSetColor: invalid document ID\");

Handle(XCAFDoc_ColorTool) colorTool =
    XCAFDoc_DocumentTool::ColorTool(it->second.doc->Main());
TDF_Label label = lookupLabel(it->second.labelRegistry, labelId);

// Components are sRGB, as CSS and hex colors are; OCCT stores linear RGB and
// converts back to sRGB for STEP's COLOUR_RGB.
Quantity_Color color(r, g, b, Quantity_TOC_sRGB);
colorTool->SetColor(label, color, XCAFDoc_ColorGen);",
        includes: &[
            "XCAFDoc_ColorTool.hxx", "XCAFDoc_DocumentTool.hxx",
            "TDF_Label.hxx", "Quantity_Color.hxx",
        ],
        category: "xcaf",
        return_type: ReturnType::Void,
    },
    MethodSpec {
        name: "xcafSetName",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::DocId("docId"),
            FacadeParam::Int("labelId"),
            FacadeParam::String("name"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
auto it = xcafDocs_.find(docId);
if (it == xcafDocs_.end())
    throw std::runtime_error(\"xcafSetName: invalid document ID\");

TDF_Label label = lookupLabel(it->second.labelRegistry, labelId);
// Embind and the crate hand over UTF-8; without the multibyte flag each byte
// would become its own character.
TDataStd_Name::Set(label, TCollection_ExtendedString(name.c_str(), true));",
        includes: &[
            "TDF_Label.hxx", "TDataStd_Name.hxx",
            "TCollection_ExtendedString.hxx",
        ],
        category: "xcaf",
        return_type: ReturnType::Void,
    },
    MethodSpec {
        name: "xcafGetLabelInfo",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::DocId("docId"), FacadeParam::Int("labelId")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
auto it = xcafDocs_.find(docId);
if (it == xcafDocs_.end())
    throw std::runtime_error(\"xcafGetLabelInfo: invalid document ID\");

TDF_Label label = lookupLabel(it->second.labelRegistry, labelId);

XCAFLabelInfo info;
info.labelId = labelId;

Handle(XCAFDoc_ShapeTool) shapeTool =
    XCAFDoc_DocumentTool::ShapeTool(it->second.doc->Main());
Handle(XCAFDoc_ColorTool) colorTool =
    XCAFDoc_DocumentTool::ColorTool(it->second.doc->Main());

// Name
Handle(TDataStd_Name) nameAttr;
if (label.FindAttribute(TDataStd_Name::GetID(), nameAttr)) {
    TCollection_ExtendedString ext = nameAttr->Get();
    // With no replacement character, the conversion yields UTF-8.
    info.name = TCollection_AsciiString(ext).ToCString();
}

// Color
Quantity_Color color;
// xcafSetColor sets the generic color; STEP import stores a style as the
// surface (or, for wireframes, curve) color instead.
if (colorTool->GetColor(label, XCAFDoc_ColorGen, color) ||
    colorTool->GetColor(label, XCAFDoc_ColorSurf, color) ||
    colorTool->GetColor(label, XCAFDoc_ColorCurv, color)) {
    info.hasColor = true;
    // sRGB, matching what xcafSetColor takes.
    color.Values(info.r, info.g, info.b, Quantity_TOC_sRGB);
}

// Assembly/component flags
info.isAssembly = shapeTool->IsAssembly(label);
info.isComponent = shapeTool->IsComponent(label);

// Shape. Only what is stale inside this label is rebuilt, so reading each part or
// sub-assembly while a document is built stays cheap.
xcafUpdate(it->second.staleAssemblies, label);
TopoDS_Shape shape;
if (shapeTool->GetShape(label, shape) && !shape.IsNull()) {
    info.shapeId = store(shape);
}

return info;",
        includes: &[
            "XCAFDoc_ShapeTool.hxx", "XCAFDoc_DocumentTool.hxx",
            "XCAFDoc_ColorTool.hxx", "TDF_Label.hxx",
            "TDataStd_Name.hxx", "TCollection_AsciiString.hxx",
            "TCollection_ExtendedString.hxx", "Quantity_Color.hxx",
        ],
        category: "xcaf",
        return_type: ReturnType::XCAFLabelInfo,
    },
    MethodSpec {
        name: "xcafGetChildLabels",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::DocId("docId"), FacadeParam::Int("parentLabelId")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
auto it = xcafDocs_.find(docId);
if (it == xcafDocs_.end())
    throw std::runtime_error(\"xcafGetChildLabels: invalid document ID\");

Handle(XCAFDoc_ShapeTool) shapeTool =
    XCAFDoc_DocumentTool::ShapeTool(it->second.doc->Main());
TDF_Label parentLabel = lookupLabel(it->second.labelRegistry, parentLabelId);

NCollection_Sequence<TDF_Label> children;
shapeTool->GetComponents(parentLabel, children);

std::vector<int> ids;
for (int i = 1; i <= children.Length(); ++i) {
    int facadeId = registerLabel(it->second, children.Value(i));
    ids.push_back(facadeId);
}
return ids;",
        includes: &[
            "XCAFDoc_ShapeTool.hxx", "XCAFDoc_DocumentTool.hxx",
            "TDF_Label.hxx", "NCollection_Sequence.hxx",
        ],
        category: "xcaf",
        return_type: ReturnType::VectorInt,
    },
    MethodSpec {
        name: "xcafGetRootLabels",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::DocId("docId")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
auto it = xcafDocs_.find(docId);
if (it == xcafDocs_.end())
    throw std::runtime_error(\"xcafGetRootLabels: invalid document ID\");

Handle(XCAFDoc_ShapeTool) shapeTool =
    XCAFDoc_DocumentTool::ShapeTool(it->second.doc->Main());

NCollection_Sequence<TDF_Label> roots;
shapeTool->GetFreeShapes(roots);

std::vector<int> ids;
for (int i = 1; i <= roots.Length(); ++i) {
    int facadeId = registerLabel(it->second, roots.Value(i));
    ids.push_back(facadeId);
}
return ids;",
        includes: &[
            "XCAFDoc_ShapeTool.hxx", "XCAFDoc_DocumentTool.hxx",
            "TDF_Label.hxx", "NCollection_Sequence.hxx",
        ],
        category: "xcaf",
        return_type: ReturnType::VectorInt,
    },
    MethodSpec {
        name: "xcafGetReferredLabel",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::DocId("docId"), FacadeParam::Int("labelId")],
        occt_class: "",
        ctor_args: "",
        // A component label is a reference: it carries a location and points at
        // the prototype label (part or sub-assembly) that holds the geometry and
        // the children. 0 means the label is not a reference.
        setup_code: "\
auto it = xcafDocs_.find(docId);
if (it == xcafDocs_.end())
    throw std::runtime_error(\"xcafGetReferredLabel: invalid document ID\");

TDF_Label label = lookupLabel(it->second.labelRegistry, labelId);

TDF_Label referred;
if (!XCAFDoc_ShapeTool::GetReferredShape(label, referred) || referred.IsNull())
    return 0;

int facadeId = registerLabel(it->second, referred);
return facadeId;",
        includes: &["XCAFDoc_ShapeTool.hxx", "TDF_Label.hxx"],
        category: "xcaf",
        return_type: ReturnType::Int,
    },
    MethodSpec {
        name: "xcafGetLabelLocation",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::DocId("docId"), FacadeParam::Int("labelId")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
auto it = xcafDocs_.find(docId);
if (it == xcafDocs_.end())
    throw std::runtime_error(\"xcafGetLabelLocation: invalid document ID\");

TDF_Label label = lookupLabel(it->second.labelRegistry, labelId);

const gp_Trsf& trsf = XCAFDoc_ShapeTool::GetLocation(label).Transformation();
std::vector<double> matrix(12);
for (int row = 1; row <= 3; ++row) {
    for (int col = 1; col <= 4; ++col) {
        matrix[static_cast<size_t>((row - 1) * 4 + (col - 1))] = trsf.Value(row, col);
    }
}
return matrix;",
        includes: &["XCAFDoc_ShapeTool.hxx", "TDF_Label.hxx", "TopLoc_Location.hxx", "gp_Trsf.hxx"],
        category: "xcaf",
        return_type: ReturnType::VectorDouble,
    },
    MethodSpec {
        name: "xcafGetSubShapeLabels",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::DocId("docId"), FacadeParam::Int("labelId")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
auto it = xcafDocs_.find(docId);
if (it == xcafDocs_.end())
    throw std::runtime_error(\"xcafGetSubShapeLabels: invalid document ID\");

TDF_Label label = lookupLabel(it->second.labelRegistry, labelId);

NCollection_Sequence<TDF_Label> subs;
XCAFDoc_ShapeTool::GetSubShapes(label, subs);

std::vector<int> ids;
for (int i = 1; i <= subs.Length(); ++i) {
    int facadeId = registerLabel(it->second, subs.Value(i));
    ids.push_back(facadeId);
}
return ids;",
        includes: &["XCAFDoc_ShapeTool.hxx", "TDF_Label.hxx", "NCollection_Sequence.hxx"],
        category: "xcaf",
        return_type: ReturnType::VectorInt,
    },
    MethodSpec {
        name: "xcafAddSubShape",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::DocId("docId"),
            FacadeParam::Int("labelId"),
            FacadeParam::ShapeId("shapeId"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
auto it = xcafDocs_.find(docId);
if (it == xcafDocs_.end())
    throw std::runtime_error(\"xcafAddSubShape: invalid document ID\");

TDF_Label label = lookupLabel(it->second.labelRegistry, labelId);

Handle(XCAFDoc_ShapeTool) shapeTool =
    XCAFDoc_DocumentTool::ShapeTool(it->second.doc->Main());

TDF_Label subLabel;
if (!shapeTool->AddSubShape(label, get(shapeId), subLabel) || subLabel.IsNull()) {
    throw std::runtime_error(
        \"xcafAddSubShape: label must be a top-level part and the shape one of its sub-shapes\");
}

int facadeId = registerLabel(it->second, subLabel);
return facadeId;",
        includes: &["XCAFDoc_ShapeTool.hxx", "XCAFDoc_DocumentTool.hxx", "TDF_Label.hxx"],
        category: "xcaf",
        return_type: ReturnType::Int,
    },
    MethodSpec {
        name: "xcafExportSTEP",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::DocId("docId")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
auto it = xcafDocs_.find(docId);
if (it == xcafDocs_.end())
    throw std::runtime_error(\"xcafExportSTEP: invalid document ID\");
xcafUpdateAll(it->second.staleAssemblies);
StepWriteOptions options;
options.unit = it->second.lengthUnit;
return writeStep(it->second.doc, options, \"xcafExportSTEP\");",
        includes: &[],
        category: "xcaf",
        return_type: ReturnType::String,
    },
    // xcafExportSTEP with the file's length unit chosen per call, as in
    // exportStepWithUnit.
    MethodSpec {
        name: "xcafExportSTEPWithUnit",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::DocId("docId"), FacadeParam::String("unit")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
auto it = xcafDocs_.find(docId);
if (it == xcafDocs_.end())
    throw std::runtime_error(\"xcafExportSTEPWithUnit: invalid document ID\");
xcafUpdateAll(it->second.staleAssemblies);
StepWriteOptions options;
options.unit = stepLengthUnit(unit, \"xcafExportSTEPWithUnit\");
return writeStep(it->second.doc, options, \"xcafExportSTEPWithUnit\");",
        includes: &[],
        category: "xcaf",
        return_type: ReturnType::String,
    },
    // xcafExportSTEP with the file's length unit and application protocol
    // chosen per call, as in exportStepWithOptions.
    MethodSpec {
        name: "xcafExportSTEPWithOptions",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::DocId("docId"),
            FacadeParam::String("unit"),
            FacadeParam::String("schema"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
auto it = xcafDocs_.find(docId);
if (it == xcafDocs_.end())
    throw std::runtime_error(\"xcafExportSTEPWithOptions: invalid document ID\");
xcafUpdateAll(it->second.staleAssemblies);
StepWriteOptions options = stepWriteOptions(unit, schema, \"xcafExportSTEPWithOptions\");
if (unit.empty())
    options.unit = it->second.lengthUnit;
return writeStep(it->second.doc, options, \"xcafExportSTEPWithOptions\");",
        includes: &[],
        category: "xcaf",
        return_type: ReturnType::String,
    },
    MethodSpec {
        name: "xcafImportSTEP",
        kind: MethodKind::CustomBody,
        params: &[FacadeParam::String("stepData")],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
const Handle(TDocStd_Document) doc = readStepDocument(stepData, getXCAFApp());
const uint32_t id = ++nextXcafId_;
xcafDocs_[id] = XCAFDocRecord{doc, {}, {}, 1};
return id;",
        includes: &["TDocStd_Application.hxx", "TDocStd_Document.hxx"],
        category: "xcaf",
        return_type: ReturnType::DocId,
    },
    MethodSpec {
        name: "xcafExportGLTF",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::DocId("docId"),
            FacadeParam::Double("linDeflection"),
            FacadeParam::Double("angDeflection"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
std::string glb = xcafExportGLB(docId, linDeflection, angDeflection);
std::string tmpPath = \"/tmp/xcaf_export.glb\";
FILE* f = fopen(tmpPath.c_str(), \"wb\");
if (!f) {
    throw std::runtime_error(\"xcafExportGLTF: cannot create temp file\");
}
size_t written = fwrite(glb.data(), 1, glb.size(), f);
fclose(f);
if (written != glb.size()) {
    throw std::runtime_error(\"xcafExportGLTF: short write to temp file\");
}
return tmpPath;",
        includes: &[],
        category: "vfs",
        return_type: ReturnType::String,
    },
    MethodSpec {
        name: "xcafExportGLB",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::DocId("docId"),
            FacadeParam::Double("linDeflection"),
            FacadeParam::Double("angDeflection"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
auto it = xcafDocs_.find(docId);
if (it == xcafDocs_.end())
    throw std::runtime_error(\"xcafExportGLB: invalid document ID\");
xcafUpdateAll(it->second.staleAssemblies);
return writeGlb(it->second.doc, linDeflection, angDeflection, GltfWriteOptions{},
                \"xcafExportGLB\");",
        includes: &[
            "XCAFDoc_ShapeTool.hxx", "XCAFDoc_DocumentTool.hxx",
            "TDF_Label.hxx", "NCollection_Sequence.hxx",
            "BRepMesh_IncrementalMesh.hxx", "RWGltf_CafWriter.hxx",
            "NCollection_IndexedDataMap.hxx", "TCollection_AsciiString.hxx",
            "Message_ProgressRange.hxx",
        ],
        category: "xcaf",
        return_type: ReturnType::Bytes,
    },
    // xcafExportGLB with the glTF writer's unit, node and mesh name formats and
    // UV export chosen per call; an empty name keeps the writer's default.
    MethodSpec {
        name: "xcafExportGLBWithOptions",
        kind: MethodKind::CustomBody,
        params: &[
            FacadeParam::DocId("docId"),
            FacadeParam::Double("linDeflection"),
            FacadeParam::Double("angDeflection"),
            FacadeParam::String("unit"),
            FacadeParam::String("nodeNameFormat"),
            FacadeParam::String("meshNameFormat"),
            FacadeParam::Bool("forceUVExport"),
        ],
        occt_class: "",
        ctor_args: "",
        setup_code: "\
auto it = xcafDocs_.find(docId);
if (it == xcafDocs_.end())
    throw std::runtime_error(\"xcafExportGLBWithOptions: invalid document ID\");
xcafUpdateAll(it->second.staleAssemblies);
GltfWriteOptions options = gltfWriteOptions(unit, nodeNameFormat, meshNameFormat, forceUVExport,
                                            \"xcafExportGLBWithOptions\");
return writeGlb(it->second.doc, linDeflection, angDeflection, options,
                \"xcafExportGLBWithOptions\");",
        includes: &[],
        category: "xcaf",
        return_type: ReturnType::Bytes,
    },
    // --- Bulk array marshalling (Embind-only heap transfer) ---
    // These let the JS wrapper move large arrays across the WASM boundary in a
    // single HEAP copy instead of N per-element push_back() crossings, which
    // measured as ~50% of the cost of point-array methods like interpolatePoints.
    // Emitted to the Embind target only (filtered out of WASI/crate in run.rs):
    // the crate marshals via wasmtime linear memory and has no use for them.
    // These never enter OCCT, so they use CustomBodyRaw (no Standard_Failure
    // catch — that would be dead code). allocBytes throws on malloc failure so
    // the JS side never silently writes a typed-array view at offset 0.
    MethodSpec {
        name: "allocBytes",
        kind: MethodKind::CustomBodyRaw,
        params: &[FacadeParam::Int("byteCount")],
        occt_class: "",
        ctor_args: "",
        setup_code: "void* p = std::malloc(static_cast<size_t>(byteCount));\nif (!p) {\n    throw std::runtime_error(\"allocBytes: malloc failed (out of WASM linear memory)\");\n}\nreturn static_cast<uint32_t>(reinterpret_cast<uintptr_t>(p));",
        includes: &["cstdlib", "stdexcept"],
        category: "marshal",
        return_type: ReturnType::Uint32,
    },
    MethodSpec {
        name: "freeBytes",
        kind: MethodKind::CustomBodyRaw,
        params: &[FacadeParam::Uint32("ptr")],
        occt_class: "",
        ctor_args: "",
        setup_code: "std::free(reinterpret_cast<void*>(static_cast<uintptr_t>(ptr)));",
        includes: &["cstdlib"],
        category: "marshal",
        return_type: ReturnType::Void,
    },
    MethodSpec {
        name: "vectorF64FromHeap",
        kind: MethodKind::CustomBodyRaw,
        params: &[FacadeParam::Uint32("ptr"), FacadeParam::Int("count")],
        occt_class: "",
        ctor_args: "",
        setup_code: "const double* p =\n    reinterpret_cast<const double*>(static_cast<uintptr_t>(ptr));\nreturn std::vector<double>(p, p + count);",
        includes: &[],
        category: "marshal",
        return_type: ReturnType::VectorDouble,
    },
    MethodSpec {
        name: "vectorU32FromHeap",
        kind: MethodKind::CustomBodyRaw,
        params: &[FacadeParam::Uint32("ptr"), FacadeParam::Int("count")],
        occt_class: "",
        ctor_args: "",
        setup_code: "const uint32_t* p =\n    reinterpret_cast<const uint32_t*>(static_cast<uintptr_t>(ptr));\nreturn std::vector<uint32_t>(p, p + count);",
        includes: &[],
        category: "marshal",
        return_type: ReturnType::VectorUint32,
    },
    MethodSpec {
        name: "vectorI32FromHeap",
        kind: MethodKind::CustomBodyRaw,
        params: &[FacadeParam::Uint32("ptr"), FacadeParam::Int("count")],
        occt_class: "",
        ctor_args: "",
        setup_code: "const int* p =\n    reinterpret_cast<const int*>(static_cast<uintptr_t>(ptr));\nreturn std::vector<int>(p, p + count);",
        includes: &[],
        category: "marshal",
        return_type: ReturnType::VectorInt,
    },
];

/// Returns the complete list of facade method specifications.
///
/// The returned slice includes both generable methods and skipped methods.
/// Filter on [`MethodKind::Skip`] to get only the methods that should
/// produce generated code.
pub fn target_methods() -> &'static [MethodSpec] {
    TARGET_METHODS
}

/// Validate the method specs before emission, returning a descriptive error
/// instead of panicking. Run as a fail-fast pass at the start of codegen so a
/// malformed hand-edited spec is rejected up front rather than producing broken
/// C++/Rust that only fails much later at the em++/cargo build.
pub fn validate(methods: &[MethodSpec]) -> Result<()> {
    let mut seen = std::collections::HashSet::new();
    for m in methods {
        if !seen.insert(m.name) {
            bail!("duplicate method name: '{}'", m.name);
        }
        if m.category != m.category.to_ascii_lowercase() {
            bail!(
                "method '{}' has non-lowercase category '{}'",
                m.name,
                m.category
            );
        }
        match m.kind {
            MethodKind::Skip => {
                if !m.params.is_empty() {
                    bail!("skipped method '{}' should have empty params", m.name);
                }
            }
            MethodKind::CustomBody => {
                if m.setup_code.is_empty() {
                    bail!("CustomBody method '{}' has empty setup_code", m.name);
                }
            }
            MethodKind::CustomBodyRaw => {}
            MethodKind::SimpleShape
            | MethodKind::BooleanOp
            | MethodKind::FilletLike
            | MethodKind::SetupShape => {
                if m.occt_class.is_empty() {
                    bail!("generable method '{}' is missing occt_class", m.name);
                }
            }
        }
        // Parameter names must be unique and non-empty within a method.
        let mut param_names = std::collections::HashSet::new();
        for p in m.params {
            let name = p.name();
            if name.is_empty() {
                bail!("method '{}' has an empty parameter name", m.name);
            }
            if !param_names.insert(name) {
                bail!(
                    "method '{}' has duplicate parameter name '{}'",
                    m.name,
                    name
                );
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn sample(name: &'static str) -> MethodSpec {
        MethodSpec {
            name,
            kind: MethodKind::CustomBody,
            params: &[],
            return_type: ReturnType::ShapeId,
            occt_class: "",
            ctor_args: "",
            setup_code: "return 0;",
            includes: &[],
            category: "test",
        }
    }

    #[test]
    fn validate_accepts_bundled_specs() {
        assert!(
            validate(target_methods()).is_ok(),
            "bundled specs failed validation: {:?}",
            validate(target_methods()).err()
        );
    }

    #[test]
    fn defeature_uses_occt_defeaturing_algorithm() {
        let spec = target_methods()
            .iter()
            .find(|method| method.name == "defeature")
            .expect("defeature method spec");

        assert!(spec.includes.contains(&"BRepAlgoAPI_Defeaturing.hxx"));
        assert!(spec.setup_code.contains("BRepAlgoAPI_Defeaturing maker"));
        assert!(
            spec.setup_code
                .contains("maker.AddFacesToRemove(facesToRemove)")
        );
        assert!(!spec.setup_code.contains("MakeThickSolidByJoin"));
    }

    #[test]
    fn validate_rejects_duplicate_method_names() {
        assert!(validate(&[sample("dup"), sample("dup")]).is_err());
    }

    #[test]
    fn validate_rejects_non_lowercase_category() {
        let mut spec = sample("x");
        spec.category = "Primitives";
        assert!(validate(&[spec]).is_err());
    }

    #[test]
    fn validate_rejects_empty_custom_body() {
        let mut spec = sample("x");
        spec.setup_code = "";
        assert!(validate(&[spec]).is_err());
    }

    #[test]
    fn validate_rejects_missing_occt_class() {
        let mut spec = sample("x");
        spec.kind = MethodKind::SimpleShape;
        assert!(validate(&[spec]).is_err());
    }

    #[test]
    fn validate_rejects_duplicate_param_names() {
        let mut spec = sample("x");
        spec.params = &[FacadeParam::Double("a"), FacadeParam::ShapeId("a")];
        assert!(validate(&[spec]).is_err());
    }
}
