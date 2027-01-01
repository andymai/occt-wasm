#include "occt_kernel.h"
#include "on_copies.h"
#include "point_in_solid.h"

#include <BOPAlgo_ArgumentAnalyzer.hxx>
#include <BOPDS_Curve.hxx>
#include <BOPDS_DS.hxx>
#include <BOPDS_FaceInfo.hxx>
#include <BOPDS_Interf.hxx>
#include <BOPDS_PaveBlock.hxx>
#include <BOPTools_AlgoTools.hxx>
#include <BOPTools_AlgoTools3D.hxx>
#include <BRepAdaptor_Curve.hxx>
#include <BRepAdaptor_Curve2d.hxx>
#include <BRepAdaptor_Surface.hxx>
#include <BRepAlgoAPI_BooleanOperation.hxx>
#include <BRepAlgoAPI_Common.hxx>
#include <BRepAlgoAPI_Cut.hxx>
#include <BRepBndLib.hxx>
#include <BRepBuilderAPI_Copy.hxx>
#include <BRepBuilderAPI_MakeEdge.hxx>
#include <BRepBuilderAPI_MakeFace.hxx>
#include <BRepBuilderAPI_MakeShapeOnMesh.hxx>
#include <BRepBuilderAPI_MakeWire.hxx>
#include <BRepBuilderAPI_ModifyShape.hxx>
#include <BRepBuilderAPI_NurbsConvert.hxx>
#include <BRepBuilderAPI_TransitionMode.hxx>
#include <BRepCheck_Analyzer.hxx>
#include <BRepClass3d_SolidClassifier.hxx>
#include <BRepExtrema_DistShapeShape.hxx>
#include <BRepFilletAPI_MakeFillet.hxx>
#include <BRepGProp.hxx>
#include <BRepGProp_Domain.hxx>
#include <BRepGProp_Face.hxx>
#include <BRepGProp_MeshProps.hxx>
#include <BRepGProp_Sinert.hxx>
#include <BRepGProp_Vinert.hxx>
#include <BRepLProp_CLProps.hxx>
#include <BRepLib_ToolTriangulatedShape.hxx>
#include <BRepMesh_IncrementalMesh.hxx>
#include <BRepOffsetAPI_DraftAngle.hxx>
#include <BRepOffsetAPI_MakeOffsetShape.hxx>
#include <BRepOffsetAPI_MakePipeShell.hxx>
#include <BRepOffsetAPI_MakeThickSolid.hxx>
#include <BRepOffsetAPI_ThruSections.hxx>
#include <BRepOffset_Analyse.hxx>
#include <BRepOffset_Error.hxx>
#include <BRepOffset_MakeOffset.hxx>
#include <BRepOffset_Mode.hxx>
#include <BRepPrimAPI_MakeBox.hxx>
#include <BRepPrimAPI_MakeCylinder.hxx>
#include <BRepPrimAPI_MakePrism.hxx>
#include <BRepTools.hxx>
#include <BRepTools_CopyModification.hxx>
#include <BRepTools_History.hxx>
#include <BRepTools_Modification.hxx>
#include <BRepTools_Modifier.hxx>
#include <BRepTools_ReShape.hxx>
#include <BRepTools_WireExplorer.hxx>
#include <BRepTopAdaptor_FClass2d.hxx>
#include <BRep_Builder.hxx>
#include <BRep_TEdge.hxx>
#include <BRep_Tool.hxx>
#include <BndLib_Add3dCurve.hxx>
#include <Bnd_Box.hxx>
#include <ChFiDS_TypeOfConcavity.hxx>
#include <Convert_ParameterisationType.hxx>
#include <DESTEP_Parameters.hxx>
#include <DE_ShapeFixParameters.hxx>
#include <ElCLib.hxx>
#include <Extrema_ExtPC.hxx>
#include <GCPnts_AbscissaPoint.hxx>
#include <GProp_GProps.hxx>
#include <Geom2dConvert.hxx>
#include <Geom2d_BSplineCurve.hxx>
#include <Geom2d_BezierCurve.hxx>
#include <Geom2d_Curve.hxx>
#include <Geom2d_Line.hxx>
#include <Geom2d_TrimmedCurve.hxx>
#include <GeomAPI_Interpolate.hxx>
#include <GeomAPI_ProjectPointOnCurve.hxx>
#include <GeomAPI_ProjectPointOnSurf.hxx>
#include <GeomAbs_CurveType.hxx>
#include <GeomAbs_JoinType.hxx>
#include <GeomAbs_SurfaceType.hxx>
#include <GeomAdaptor_Curve.hxx>
#include <GeomConvert.hxx>
#include <GeomConvert_BSplineSurfaceToBezierSurface.hxx>
#include <Geom_BSplineCurve.hxx>
#include <Geom_BSplineSurface.hxx>
#include <Geom_BezierCurve.hxx>
#include <Geom_BezierSurface.hxx>
#include <Geom_Curve.hxx>
#include <Geom_CylindricalSurface.hxx>
#include <Geom_Line.hxx>
#include <Geom_Plane.hxx>
#include <Geom_RectangularTrimmedSurface.hxx>
#include <Geom_Surface.hxx>
#include <Geom_SurfaceOfLinearExtrusion.hxx>
#include <Geom_SurfaceOfRevolution.hxx>
#include <Geom_SweptSurface.hxx>
#include <Geom_TrimmedCurve.hxx>
#include <IFSelect_ReturnStatus.hxx>
#include <IntCurvesFace_Intersector.hxx>
#include <IntTools_Curve.hxx>
#include <Message_ProgressRange.hxx>
#include <NCollection_Array1.hxx>
#include <NCollection_Array2.hxx>
#include <NCollection_HArray1.hxx>
#include <NCollection_IndexedDataMap.hxx>
#include <NCollection_IndexedMap.hxx>
#include <NCollection_List.hxx>
#include <NCollection_Map.hxx>
#include <NCollection_Sequence.hxx>
#include <NCollection_Vec3.hxx>
#include <OSD.hxx>
#include <OSD_FileSystem.hxx>
#include <Poly_Triangle.hxx>
#include <Poly_Triangulation.hxx>
#include <Poly_TriangulationParameters.hxx>
#include <Precision.hxx>
#include <Quantity_Color.hxx>
#include <RWGltf_CafWriter.hxx>
#include <RWStl_Reader.hxx>
#include <STEPCAFControl_Reader.hxx>
#include <STEPCAFControl_Writer.hxx>
#include <STEPControl_Reader.hxx>
#include <STEPControl_StepModelType.hxx>
#include <STEPControl_Writer.hxx>
#include <ShapeProcess.hxx>
#include <ShapeUpgrade_UnifySameDomain.hxx>
#include <Standard_Failure.hxx>
#include <Standard_ReadLineBuffer.hxx>
#include <StepData_StepModel.hxx>
#include <TDataStd_Name.hxx>
#include <TNaming_Builder.hxx>
#include <TopAbs_Orientation.hxx>
#include <TopAbs_ShapeEnum.hxx>
#include <TopExp.hxx>
#include <TopExp_Explorer.hxx>
#include <TopLoc_Location.hxx>
#include <TopTools_ShapeMapHasher.hxx>
#include <TopoDS.hxx>
#include <TopoDS_Compound.hxx>
#include <TopoDS_Edge.hxx>
#include <TopoDS_Face.hxx>
#include <TopoDS_Iterator.hxx>
#include <TopoDS_Vertex.hxx>
#include <TopoDS_Wire.hxx>
#include <UnitsMethods.hxx>
#include <XCAFDoc_ColorTool.hxx>
#include <XCAFDoc_ColorType.hxx>
#include <XCAFDoc_DocumentTool.hxx>
#include <XCAFDoc_ShapeTool.hxx>
#include <algorithm>
#include <array>
#include <cctype>
#include <cmath>
#include <cstdlib>
#include <gp_Ax1.hxx>
#include <gp_Ax2.hxx>
#include <gp_Ax3.hxx>
#include <gp_Circ.hxx>
#include <gp_Dir.hxx>
#include <gp_Pln.hxx>
#include <gp_Pnt.hxx>
#include <gp_Pnt2d.hxx>
#include <gp_Trsf.hxx>
#include <gp_Vec.hxx>
#include <gp_Vec2d.hxx>
#include <gp_XYZ.hxx>
#include <iomanip>
#include <istream>
#include <limits>
#include <memory>
#include <set>
#include <sstream>
#include <stdexcept>
#include <unordered_map>
#include <unordered_set>
#include <utility>
#include <vector>

// --- XCAF helpers (used by generated xcaf methods) ---

namespace {

// XCAFApp_Application without its constructor, which registers a presentation
// driver for OCCT's own viewer (TPrsStd_DriverTable / XCAFPrs_Driver). Nothing
// here displays a document, but that one call links the AIS, PrsDim and V3d
// code (TKVCAF, TKV3d, part of TKService) into the module: about 1 MB of the
// .wasm. InitDocument is the part the XCAF methods depend on, and it is the
// same call XCAFApp_Application::InitDocument makes.
class XcafApplication : public TDocStd_Application {
  public:
    const char* ResourcesName() override {
        return "XCAF";
    }

    void InitDocument(const Handle(CDM_Document) & doc) const override {
        XCAFDoc_DocumentTool::Set(Handle(TDocStd_Document)::DownCast(doc)->Main());
    }
};

} // namespace

const Handle(TDocStd_Application) & getXCAFApp() {
    static Handle(TDocStd_Application) app;
    if (app.IsNull()) {
        app = new XcafApplication;
    }
    return app;
}

TDF_Label lookupLabel(const std::map<int, TDF_Label>& registry, int labelId) {
    auto it = registry.find(labelId);
    if (it == registry.end()) {
        throw std::runtime_error("invalid label ID: " + std::to_string(labelId));
    }
    return it->second;
}

namespace {

// The label that owns what `label` places, through any chain of references.
TDF_Label resolveReferences(TDF_Label label) {
    TDF_Label referred;
    while (XCAFDoc_ShapeTool::GetReferredShape(label, referred)) {
        label = referred;
    }
    return label;
}

// `seen` keeps a prototype that many components share from being walked again.
bool labelContains(const TDF_Label& item, const TDF_Label& target,
                   std::unordered_set<TDF_Label>& seen) {
    if (item == target) {
        return true;
    }
    if (!seen.insert(item).second) {
        return false;
    }
    TDF_Label referred;
    if (XCAFDoc_ShapeTool::GetReferredShape(item, referred)) {
        return labelContains(referred, target, seen);
    }
    NCollection_Sequence<TDF_Label> components;
    XCAFDoc_ShapeTool::GetComponents(item, components);
    for (int i = 1; i <= components.Length(); ++i) {
        if (labelContains(components.Value(i), target, seen)) {
            return true;
        }
    }
    return false;
}

// True when `matches` holds for a label that XCAFDoc_ShapeTool::AddShape would reuse
// for `shape` or, as it does for a compound it has not seen, for one of its members.
bool anyReusedLabel(const XCAFDoc_ShapeTool& shapeTool, const TopoDS_Shape& shape,
                    const std::function<bool(const TDF_Label&)>& matches) {
    const TopoDS_Shape unlocated = shape.Located(TopLoc_Location());
    TDF_Label found;
    if (shapeTool.FindShape(shape, found, true) || shapeTool.FindShape(unlocated, found, true)) {
        return matches(found);
    }
    if (shape.ShapeType() != TopAbs_COMPOUND) {
        return false;
    }
    for (TopoDS_Iterator it(unlocated); it.More(); it.Next()) {
        // AddShape looks a compound's member up without its location.
        if (anyReusedLabel(shapeTool, it.Value().Located(TopLoc_Location()), matches)) {
            return true;
        }
    }
    return false;
}

// Appends the assemblies that hold `label` as a component. A located shape puts a top-level
// reference between the two, so those are followed.
void appendAssembliesUsing(const TDF_Label& label, std::vector<TDF_Label>& assemblies) {
    NCollection_Sequence<TDF_Label> users;
    XCAFDoc_ShapeTool::GetUsers(label, users);
    for (int i = 1; i <= users.Length(); ++i) {
        const TDF_Label user = users.Value(i);
        if (XCAFDoc_ShapeTool::IsAssembly(user.Father())) {
            assemblies.push_back(user.Father());
        } else {
            appendAssembliesUsing(user, assemblies);
        }
    }
}

// Rebuilds the compound of `assembly` if it is stale, after the stale ones inside it.
// XCAFDoc_ShapeTool::UpdateAssemblies is not used, for two reasons:
// - It does not walk past a component that refers to another reference, as one placed by a
//   located shape does, so an assembly behind such a component keeps its old compound.
// - It finds changes by comparing locations, which compare by identity. AddShape rewrites
//   a compound's empty locations in place, so it replaced compounds that had not changed,
//   and a handle to one, placed again, made a detached copy of the assembly.
void rebuildAssembly(const TDF_Label& assembly, std::unordered_set<TDF_Label>& stale) {
    if (stale.erase(assembly) == 0) {
        return;
    }
    NCollection_Sequence<TDF_Label> components;
    XCAFDoc_ShapeTool::GetComponents(assembly, components);
    TopoDS_Compound compound;
    BRep_Builder builder;
    builder.MakeCompound(compound);
    for (int i = 1; i <= components.Length(); ++i) {
        rebuildAssembly(resolveReferences(components.Value(i)), stale);
        const TopoDS_Shape shape = XCAFDoc_ShapeTool::GetShape(components.Value(i));
        if (!shape.IsNull()) {
            builder.Add(compound, shape);
        }
    }
    TNaming_Builder naming(assembly);
    naming.Generated(compound);
}

// By value, not by form: OCCT's "empty" location is a scale of 1.
bool xcafMovesNothing(const TopLoc_Location& location) {
    const gp_Trsf trsf = location.Transformation();
    for (int row = 1; row <= 3; ++row) {
        for (int column = 1; column <= 4; ++column) {
            if (trsf.Value(row, column) != (row == column ? 1.0 : 0.0)) {
                return false;
            }
        }
    }
    return true;
}

} // namespace

bool xcafContains(const TDF_Label& item, const TDF_Label& target) {
    // A free label is no component's target, so only the label itself holds it. This keeps
    // the check cheap while components go into a root.
    if (XCAFDoc_ShapeTool::IsFree(target)) {
        return item == target;
    }
    std::unordered_set<TDF_Label> seen;
    return labelContains(item, target, seen);
}

bool xcafShapeHolds(const XCAFDoc_ShapeTool& shapeTool, const TopoDS_Shape& shape,
                    const TDF_Label& target, bool targetMovesItsGeometry) {
    return anyReusedLabel(shapeTool, shape, [&](const TDF_Label& found) {
        return !(targetMovesItsGeometry && found == target) && xcafContains(found, target);
    });
}

TopoDS_Shape xcafGeometryToMove(const TDF_Label& label) {
    if (XCAFDoc_ShapeTool::IsAssembly(label) || !XCAFDoc_ShapeTool::IsSimpleShape(label)) {
        return TopoDS_Shape();
    }
    const TopoDS_Shape own = XCAFDoc_ShapeTool::GetShape(label);
    if (own.IsNull() || (own.ShapeType() == TopAbs_COMPOUND && own.NbChildren() == 0)) {
        return TopoDS_Shape();
    }
    return own;
}

gp_Trsf xcafRigidPlacement(const std::array<double, 12>& m, const char* op) {
    // Wide enough for a matrix that passed through single precision.
    constexpr double tolerance = 1e-6;
    for (const double value : m) {
        if (!std::isfinite(value)) {
            throw std::runtime_error(std::string(op) + ": the matrix must be finite");
        }
    }
    const gp_XYZ rows[3] = {{m[0], m[1], m[2]}, {m[4], m[5], m[6]}, {m[8], m[9], m[10]}};
    // SetValues does not check this: it reads a mirror or a scale as such, and straightens
    // a shear without a word.
    for (int i = 0; i < 3; ++i) {
        for (int j = i; j < 3; ++j) {
            if (std::abs(rows[i].Dot(rows[j]) - (i == j ? 1.0 : 0.0)) > tolerance) {
                throw std::runtime_error(std::string(op) +
                                         ": the matrix must be rigid, with no scale or shear");
            }
        }
    }
    if (rows[0].Dot(rows[1].Crossed(rows[2])) < 0.0) {
        throw std::runtime_error(std::string(op) + ": the matrix must be rigid, with no mirror");
    }
    gp_Trsf trsf;
    trsf.SetValues(m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7], m[8], m[9], m[10], m[11]);
    // An imprecise rotation leaves a scale near 1, which a location refuses.
    trsf.SetScaleFactor(1.0);
    return trsf;
}

TopoDS_Shape xcafSoleMember(const XCAFDoc_ShapeTool& shapeTool, const TopoDS_Shape& shape) {
    TDF_Label held;
    if (shape.ShapeType() != TopAbs_COMPOUND || !xcafMovesNothing(shape.Location()) ||
        shapeTool.FindShape(shape, held, true) ||
        shapeTool.FindShape(shape.Located(TopLoc_Location()), held, true)) {
        return shape;
    }
    TopoDS_Iterator it(shape);
    if (!it.More()) {
        return shape;
    }
    const TopoDS_Shape member = it.Value();
    it.Next();
    if (it.More() || member.ShapeType() == TopAbs_COMPOUND ||
        member.ShapeType() == TopAbs_COMPSOLID || !xcafMovesNothing(member.Location())) {
        return shape;
    }
    return member.Located(TopLoc_Location());
}

TopoDS_Shape
xcafStandIn(const XCAFDoc_ShapeTool& shapeTool,
            const NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher>& wrappers,
            const TopoDS_Shape& shape) {
    if (shape.IsNull()) {
        return shape;
    }
    const TopoDS_Shape unlocated = shape.Located(TopLoc_Location());
    TDF_Label held;
    if (!wrappers.Contains(unlocated) || shapeTool.FindShape(shape, held, true) ||
        shapeTool.FindShape(unlocated, held, true)) {
        return shape;
    }
    const TopLoc_Location location =
        xcafMovesNothing(shape.Location()) ? TopLoc_Location() : shape.Location();
    return TopoDS_Iterator(unlocated).Value().Located(location);
}

TDF_Label xcafAddAsAssembly(XCAFDoc_ShapeTool& shapeTool, const TopoDS_Shape& shape) {
    TDF_Label known;
    const bool isKnown = shapeTool.FindShape(shape, known, true) ||
                         shapeTool.FindShape(shape.Located(TopLoc_Location()), known, true);
    return shapeTool.AddShape(shape, Standard_True, !isKnown);
}

void xcafMarkStale(std::unordered_set<TDF_Label>& stale, const TDF_Label& assembly) {
    std::vector<TDF_Label> pending{assembly};
    while (!pending.empty()) {
        const TDF_Label label = pending.back();
        pending.pop_back();
        // Everything above a label that is already stale is stale too.
        if (stale.insert(label).second) {
            appendAssembliesUsing(label, pending);
        }
    }
}

void xcafUpdate(std::unordered_set<TDF_Label>& stale, const TDF_Label& label) {
    if (!stale.empty()) {
        rebuildAssembly(resolveReferences(label), stale);
    }
}

void xcafUpdateAll(std::unordered_set<TDF_Label>& stale) {
    while (!stale.empty()) {
        const TDF_Label next = *stale.begin();
        rebuildAssembly(next, stale);
    }
}

void xcafUpdateBeforeAddShape(const XCAFDoc_ShapeTool& shapeTool,
                              std::unordered_set<TDF_Label>& stale, const TopoDS_Shape& shape) {
    if (shape.IsNull()) {
        return;
    }
    // A rebuilt label no longer matches its old compound, so AddShape then searches that
    // compound's members instead. Search again until nothing it would reuse is stale.
    const auto rebuildsStale = [&](const TDF_Label& found) {
        const TDF_Label owner = resolveReferences(found);
        if (stale.count(owner) == 0) {
            return false;
        }
        rebuildAssembly(owner, stale);
        return true;
    };
    while (!stale.empty() && anyReusedLabel(shapeTool, shape, rebuildsStale)) {
    }
}

// --- Sweep inputs ---

namespace {

void requireUsableEdges(const TopoDS_Shape& shape, const std::string& subject) {
    bool hasEdge = false;
    for (TopExp_Explorer ex(shape, TopAbs_EDGE); ex.More(); ex.Next()) {
        if (BRep_Tool::Degenerated(TopoDS::Edge(ex.Current()))) {
            throw std::runtime_error(subject + " has a degenerate edge");
        }
        hasEdge = true;
    }
    if (!hasEdge) {
        throw std::runtime_error(subject + " has no edge");
    }
    GProp_GProps props;
    BRepGProp::LinearProperties(shape, props);
    if (!(props.Mass() > Precision::Confusion())) {
        throw std::runtime_error(subject + " has no length");
    }
}

} // namespace

void requireSweepWire(const TopoDS_Shape& wire, const char* op, const char* what) {
    const std::string subject = std::string(op) + ": the " + what;
    if (wire.IsNull() || wire.ShapeType() != TopAbs_WIRE) {
        throw std::runtime_error(subject + " must be a wire");
    }
    requireUsableEdges(wire, subject);
}

void requireSweepProfile(const TopoDS_Shape& profile, const char* op) {
    const std::string subject = std::string(op) + ": the profile";
    if (profile.IsNull()) {
        throw std::runtime_error(subject + " is null");
    }
    if (profile.ShapeType() == TopAbs_WIRE || profile.ShapeType() == TopAbs_EDGE) {
        requireUsableEdges(profile, subject);
        return;
    }
    // MakePipe sweeps faces, shells and compounds too, and reaches the same edges.
    for (TopExp_Explorer ex(profile, TopAbs_EDGE); ex.More(); ex.Next()) {
        if (BRep_Tool::Degenerated(TopoDS::Edge(ex.Current()))) {
            throw std::runtime_error(subject + " has a degenerate edge");
        }
    }
    for (TopExp_Explorer ex(profile, TopAbs_WIRE); ex.More(); ex.Next()) {
        if (!TopExp_Explorer(ex.Current(), TopAbs_EDGE).More()) {
            throw std::runtime_error(subject + " has a wire with no edge");
        }
    }
}

int sweepSegmentLimit(const TopoDS_Shape& profile) {
    // At most 15 coefficients (OCCT caps the degree at 14) of 8 bytes, for 3 coordinates
    // and a weight at each pole, in at most 512 MB. A line or a conic converts to fewer
    // than 16 poles.
    constexpr int spansTimesPoles = (512 * 1024 * 1024) / (15 * 4 * 8);
    int poles = 0;
    for (TopExp_Explorer ex(profile, TopAbs_EDGE); ex.More(); ex.Next()) {
        const BRepAdaptor_Curve curve(TopoDS::Edge(ex.Current()));
        if (curve.GetType() == GeomAbs_BSplineCurve) {
            poles += curve.BSpline()->NbPoles();
        } else if (curve.GetType() == GeomAbs_BezierCurve) {
            poles += curve.Bezier()->NbPoles();
        } else {
            poles += 16;
        }
    }
    return std::max(1, spansTimesPoles / std::max(poles, 16));
}

// --- Transformed edges ---

void unwrapEdgeCurves(const TopoDS_Shape& shape) {
    NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher> edges;
    TopExp::MapShapes(shape, TopAbs_EDGE, edges);
    BRep_Builder builder;
    for (int i = 1; i <= edges.Extent(); ++i) {
        const TopoDS_Edge& edge = TopoDS::Edge(edges(i));
        TopLoc_Location location;
        double first = 0.0;
        double last = 0.0;
        const Handle(Geom_TrimmedCurve) trimmed =
            occ::down_cast<Geom_TrimmedCurve>(BRep_Tool::Curve(edge, location, first, last));
        if (trimmed.IsNull()) {
            continue;
        }
        builder.UpdateEdge(edge, trimmed->BasisCurve(), location, BRep_Tool::Tolerance(edge));
        builder.Range(edge, first, last, Standard_True);
    }
}

// --- Offset inputs and results ---

TopoDS_Shape soleMember(const TopoDS_Shape& shape) {
    if (!shape.IsNull() && shape.ShapeType() == TopAbs_COMPOUND) {
        TopoDS_Iterator it(shape);
        if (it.More()) {
            const TopoDS_Shape member = it.Value();
            it.Next();
            if (!it.More()) {
                return soleMember(member);
            }
        }
    }
    return shape;
}

const TopoDS_Shape& requireShape(const TopoDS_Shape& shape, const char* op) {
    const bool empty =
        !shape.IsNull() && shape.ShapeType() == TopAbs_COMPOUND && !TopoDS_Iterator(shape).More();
    if (shape.IsNull() || empty) {
        throw std::runtime_error(std::string(op) + ": operation failed, with no result");
    }
    return shape;
}

void requireHashUpperBound(int hashUpperBound) {
    if (hashUpperBound <= 0) {
        throw std::runtime_error("hashUpperBound must be positive");
    }
}

std::string failureMessage(const char* op, const Standard_Failure& failure) {
    const char* what = failure.what();
    return std::string(op) + ": " +
           (what != nullptr && *what != '\0' ? what : failure.ExceptionType());
}

void requireFinite(const char* op, std::initializer_list<std::pair<const char*, double>> params) {
    for (const auto& [name, value] : params) {
        if (!std::isfinite(value)) {
            throw std::runtime_error(std::string(op) + ": " + name + " must be finite");
        }
    }
}

void requireFinite(const char* op, const char* param, const std::vector<double>& values) {
    for (const double value : values) {
        if (!std::isfinite(value)) {
            requireFinite(op, {{param, value}});
        }
    }
}

void requireNumber(const char* op, const char* param, double value) {
    if (std::isnan(value)) {
        throw std::runtime_error(std::string(op) + ": " + param + " must be a number");
    }
}

void addDraftFace(BRepOffsetAPI_DraftAngle& maker, const TopoDS_Shape& solid,
                  const TopoDS_Shape& face, uint32_t faceId, const gp_Dir& pull, double angle,
                  const gp_Pln& neutralPlane, const char* op) {
    maker.Add(TopoDS::Face(face), pull, angle, neutralPlane);
    const std::string failure =
        std::string(op) + ": face " + std::to_string(faceId) + " cannot be drafted";
    if (!maker.AddDone()) {
        throw std::runtime_error(failure);
    }
    // OCCT reads the curve of each edge that ends at a corner of these faces. The tip of a cone is
    // an edge without a curve, and that read is a WASM trap.
    NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher> corners;
    for (const TopoDS_Shape& drafted : maker.ModifiedFaces()) {
        TopExp::MapShapes(drafted, TopAbs_VERTEX, corners);
    }
    for (TopExp_Explorer edges(solid, TopAbs_EDGE); edges.More(); edges.Next()) {
        const TopoDS_Edge& edge = TopoDS::Edge(edges.Current());
        if (BRep_Tool::Degenerated(edge) && corners.Contains(TopExp::FirstVertex(edge))) {
            throw std::runtime_error(failure + ", because it ends in a tip");
        }
    }
}

const TopoDS_Shape& requireInwardResult(const TopoDS_Shape& result, const TopoDS_Shape& input,
                                        double depth, const char* op) {
    if (input.IsNull() || input.ShapeType() != TopAbs_SOLID) {
        return result;
    }
    GProp_GProps before;
    volumeProperties(input, before);
    // OCCT grows an inside-out solid where it shrinks a right-way-out one, so the sizes below
    // tell nothing about it.
    if (!(before.Mass() > 0.0)) {
        return result;
    }
    const std::string failure = std::string(op) + ": operation failed, ";
    if (depth > 0.0) {
        GProp_GProps after;
        volumeProperties(result, after);
        // The caller turns a result that is inside out the right way round afterwards.
        const double left = std::abs(after.Mass());
        if (!(left > 0.0)) {
            throw std::runtime_error(failure + "nothing is left of the solid");
        }
        // A result that is the input as it was holds the same volume, to the last digits.
        if (!(before.Mass() - left > 1e-9 * before.Mass())) {
            throw std::runtime_error(failure + "the solid is too thin for this depth");
        }
    }
    if (!BRepCheck_Analyzer(result).IsValid() && BRepCheck_Analyzer(input).IsValid()) {
        throw std::runtime_error(failure + "the result is not a valid solid");
    }
    return result;
}

BorrowedOperands::BorrowedOperands(const NCollection_List<TopoDS_Shape>& operands) {
    NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher> parts;
    for (const TopoDS_Shape& operand : operands) {
        TopExp::MapShapes(operand.Located(TopLoc_Location()), parts, false, false);
    }
    for (const TopoDS_Shape& part : parts) {
        const Flags flags{part.Modified(), part.Checked()};
        if (const auto vertex = occ::down_cast<BRep_TVertex>(part.TShape())) {
            vertices_.push_back({vertex, vertex->Tolerance(), flags});
        } else if (const auto edge = occ::down_cast<BRep_TEdge>(part.TShape())) {
            edges_.push_back({edge, edge->Tolerance(), flags, edge->Curves()});
        }
    }
}

namespace {

// OCCT calculates the curve of an edge on a plane where it needs one, so the result does not need
// the ones that a boolean stored.
bool hasNewCurve(const NCollection_List<Handle(BRep_CurveRepresentation)>& before,
                 const NCollection_List<Handle(BRep_CurveRepresentation)>& after) {
    return std::any_of(after.begin(), after.end(), [&](const auto& curve) {
        return std::find(before.begin(), before.end(), curve) == before.end() &&
               !(curve->IsCurveOnSurface() && !curve->Surface().IsNull() &&
                 curve->Surface()->IsKind(STANDARD_TYPE(Geom_Plane)));
    });
}

} // namespace

TopoDS_Shape BorrowedOperands::giveBack(const TopoDS_Shape& result, BRepTools_History& history) {
    std::unordered_map<const TopoDS_TShape*, Handle(TopoDS_TShape)> copies;
    for (const Vertex& vertex : vertices_) {
        if (vertex.stored->Tolerance() != vertex.tolerance) {
            const auto copy = occ::down_cast<BRep_TVertex>(vertex.stored->EmptyCopy());
            copy->ChangePoints() = vertex.stored->Points();
            copies[vertex.stored.get()] = copy;
        }
    }
    for (const Edge& edge : edges_) {
        if (edge.stored->Tolerance() != edge.tolerance ||
            hasNewCurve(edge.curves, edge.stored->Curves())) {
            TopoDS_Edge original, copy;
            original.TShape(edge.stored);
            copy.TShape(edge.stored->EmptyCopy());
            for (TopoDS_Iterator vertex(original, false); vertex.More(); vertex.Next()) {
                BRep_Builder().Add(copy, vertex.Value());
            }
            copy.Closed(original.Closed());
            copies[edge.stored.get()] = copy.TShape();
        }
    }
    restore();
    if (copies.empty()) {
        return result;
    }

    NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher> parts;
    TopExp::MapShapes(result, parts);
    BRepTools_ReShape replacer;
    for (const TopoDS_Shape& part : parts) {
        if (const auto found = copies.find(part.TShape().get()); found != copies.end()) {
            TopoDS_Shape copy = part;
            copy.TShape(found->second);
            replacer.Replace(part, copy);
        }
    }
    const TopoDS_Shape own = replacer.Apply(result);
    history.Merge(replacer.History());
    return own;
}

void BorrowedOperands::restore() {
    const auto setFlags = [](TopoDS_TShape& shape, const Flags& flags) {
        shape.Modified(flags.isModified);
        shape.Checked(flags.isChecked);
    };
    for (const Vertex& vertex : vertices_) {
        vertex.stored->Tolerance(vertex.tolerance);
        setFlags(*vertex.stored, vertex.flags);
    }
    for (const Edge& edge : edges_) {
        edge.stored->Tolerance(edge.tolerance);
        edge.stored->ChangeCurves() = edge.curves;
        setFlags(*edge.stored, edge.flags);
    }
}

namespace {

// The edges of the faces of an intersection, with the boxes that OCCT made for them.
class BorderEdges {
  public:
    explicit BorderEdges(const BOPDS_DS& intersection) : intersection_(intersection) {}

    bool have(int face, const gp_Pnt& point) {
        for (const auto& [box, edge] : edgesOf(face)) {
            if (!box.IsOut(point) && isNear(point, edge)) {
                return true;
            }
        }
        return false;
    }

  private:
    using Edges = std::vector<std::pair<Bnd_Box, TopoDS_Edge>>;
    static constexpr double kNear = 1e-5;

    const Edges& edgesOf(int face) {
        const auto [found, isNew] = edges_.try_emplace(face);
        if (isNew) {
            for (TopExp_Explorer ex(intersection_.Shape(face), TopAbs_EDGE); ex.More(); ex.Next()) {
                const TopoDS_Edge& edge = TopoDS::Edge(ex.Current());
                if (!BRep_Tool::Degenerated(edge)) {
                    Bnd_Box box = intersection_.ShapeInfo(intersection_.Index(edge)).Box();
                    box.Enlarge(kNear);
                    found->second.emplace_back(box, edge);
                }
            }
        }
        return found->second;
    }

    static bool isNear(const gp_Pnt& point, const TopoDS_Edge& edge) {
        const BRepAdaptor_Curve curve(edge);
        Extrema_ExtPC nearest;
        nearest.Initialize(curve, curve.FirstParameter(), curve.LastParameter());
        nearest.Perform(point);
        double distance = std::min(point.SquareDistance(curve.Value(curve.FirstParameter())),
                                   point.SquareDistance(curve.Value(curve.LastParameter())));
        for (int i = 1; nearest.IsDone() && i <= nearest.NbExt(); ++i) {
            distance = std::min(distance, nearest.SquareDistance(i));
        }
        return distance < kNear * kNear;
    }

    const BOPDS_DS& intersection_;
    std::unordered_map<int, Edges> edges_;
};

// If the curve goes around a point where the faces touch. In all of the loop, the space between the
// faces is then less than the precision of OCCT.
bool isTouch(const IntTools_Curve& crossing, const BOPDS_ShapeInfo& one,
             const BOPDS_ShapeInfo& other) {
    double first = 0.0, last = 0.0;
    gp_Pnt start, end;
    if (crossing.Curve().IsNull() || !crossing.Bounds(first, last, start, end) ||
        start.Distance(end) > Precision::Confusion()) {
        return false;
    }
    Bnd_Box extent;
    BndLib_Add3dCurve::Add(GeomAdaptor_Curve(crossing.Curve(), first, last), 0.0, extent);
    for (const BOPDS_ShapeInfo* face : {&one, &other}) {
        if (!face->Box().IsOpen() && extent.SquareExtent() > 1e-6 * face->Box().SquareExtent()) {
            return false;
        }
    }
    const auto areClose = [&](const gp_Pnt& point) {
        const GeomAPI_ProjectPointOnSurf onOne(point,
                                               BRep_Tool::Surface(TopoDS::Face(one.Shape())));
        const GeomAPI_ProjectPointOnSurf onOther(point,
                                                 BRep_Tool::Surface(TopoDS::Face(other.Shape())));
        return onOne.NbPoints() > 0 && onOther.NbPoints() > 0 &&
               onOne.NearestPoint().Distance(onOther.NearestPoint()) < Precision::Confusion();
    };
    std::array<gp_XYZ, 8> around;
    gp_XYZ middle;
    for (size_t i = 0; i < around.size(); ++i) {
        around[i] = crossing.Curve()->Value(first + (last - first) * i / around.size()).XYZ();
        middle += around[i] / around.size();
    }
    return areClose(middle) && std::all_of(around.begin(), around.end(), [&](const gp_XYZ& point) {
               return areClose((point + middle) / 2);
           });
}

bool startsWhereEdgesMeet(const IntTools_Curve& crossing, int one, int other,
                          BorderEdges& borders) {
    // OCCT splits the faces correctly along a line or a conic.
    const Handle(Geom_BSplineCurve) curve = Handle(Geom_BSplineCurve)::DownCast(crossing.Curve());
    if (curve.IsNull()) {
        return false;
    }
    const double first = curve->FirstParameter(), last = curve->LastParameter();
    const auto isOnBoth = [&](double at) {
        const gp_Pnt point = curve->Value(at);
        return borders.have(one, point) && borders.have(other, point);
    };
    // A curve that stays on the edges is not a crossing.
    return (isOnBoth(first) || isOnBoth(last)) && !isOnBoth(0.6 * first + 0.4 * last);
}

} // namespace

void CurveFiller::PerformFF(const Message_ProgressRange& range) {
    BOPAlgo_PaveFiller::PerformFF(range);
    if (HasErrors() || keepsTouches) {
        return;
    }
    for (BOPDS_InterfFF& pair : myDS->InterfFF()) {
        int one = 0, other = 0;
        pair.Indices(one, other);
        NCollection_DynamicArray<BOPDS_Curve> kept;
        for (const BOPDS_Curve& curve : pair.Curves()) {
            if (!isTouch(curve.Curve(), myDS->ShapeInfo(one), myDS->ShapeInfo(other))) {
                kept.Append(curve);
            }
        }
        if (kept.Length() < pair.Curves().Length()) {
            pair.ChangeCurves() = kept;
        }
    }
}

bool crossesWhereEdgesMeet(BOPDS_DS& intersection) {
    BorderEdges borders(intersection);
    for (const BOPDS_InterfFF& pair : intersection.InterfFF()) {
        int one = 0, other = 0;
        pair.Indices(one, other);
        for (const BOPDS_Curve& curve : pair.Curves()) {
            if (startsWhereEdgesMeet(curve.Curve(), one, other, borders)) {
                return true;
            }
        }
    }
    return false;
}

namespace {

// The points where a ray goes through a freeform face. `IntCurvesFace_Intersector` can take 0.2 s
// for one ray through a face that winds many times, such as a screw thread.
class FreeformFace {
  public:
    // Out of line for a repeatable WASI build, as tangentAngle. Inlined into Rays, the order of two
    // exception handlers changed from one compile to the next.
    [[gnu::noinline]] explicit FreeformFace(const TopoDS_Face& face)
        : surface_(face), border_(face, Precision::PConfusion()),
          first_(surface_.FirstUParameter(), surface_.FirstVParameter()),
          last_(surface_.LastUParameter(), surface_.LastVParameter()) {
        const auto cellsFor = [](int intervals) { return std::clamp(4 * intervals, 12, 400); };
        int inU = cellsFor(surface_.NbUIntervals(GeomAbs_CN));
        int inV = cellsFor(surface_.NbVIntervals(GeomAbs_CN));
        if (inU * inV > 50'000) {
            inU /= 2;
            inV /= 2;
        }
        step_.SetCoord((last_.X() - first_.X()) / inU, (last_.Y() - first_.Y()) / inV);
        // A row is short when it goes across the direction with more cells.
        const bool alongU = inU < inV;
        rows_.resize(alongU ? inV : inU);
        for (int i = 0; i < inU; ++i) {
            for (int j = 0; j < inV; ++j) {
                Row& row = rows_[alongU ? j : i];
                Cell& cell = row.cells.emplace_back();
                cell.middle = first_ + gp_XY((i + 0.5) * step_.X(), (j + 0.5) * step_.Y());
                gp_XYZ mean;
                for (const auto& [u, v] :
                     {std::pair{-0.5, -0.5}, {-0.5, 0.5}, {0.5, -0.5}, {0.5, 0.5}}) {
                    const gp_Pnt corner = surface_.Value(cell.middle.X() + u * step_.X(),
                                                         cell.middle.Y() + v * step_.Y());
                    cell.box.Add(corner);
                    mean += corner.XYZ() / 4;
                }
                const gp_Pnt middle = surface_.Value(cell.middle.X(), cell.middle.Y());
                cell.box.Add(middle);
                cell.box.Enlarge(2.0 * middle.Distance(mean) + Precision::Confusion());
                row.box.Add(cell.box);
            }
        }
    }

    int hits(const gp_Lin& ray) const {
        const gp_Ax2 across(ray.Location(), ray.Direction());
        std::vector<gp_XY> found;
        int count = 0;
        for (const Row& row : rows_) {
            if (row.box.IsOut(ray)) {
                continue;
            }
            for (const Cell& cell : row.cells) {
                if (cell.box.IsOut(ray)) {
                    continue;
                }
                // Where the face folds, a ray can go through one cell more than one time.
                for (const auto& [u, v] : kStarts) {
                    gp_XY at = cell.middle + gp_XY(u * step_.X(), v * step_.Y());
                    if (!follow(across, cell.middle, at) ||
                        std::any_of(found.begin(), found.end(), [&](const gp_XY& other) {
                            return std::abs(at.X() - other.X()) < 1e-5 * step_.X() &&
                                   std::abs(at.Y() - other.Y()) < 1e-5 * step_.Y();
                        })) {
                        continue;
                    }
                    found.push_back(at);
                    const gp_Vec way(ray.Location(), surface_.Value(at.X(), at.Y()));
                    count += way.Dot(ray.Direction()) > 0.0 && border_.Perform(at) != TopAbs_OUT;
                }
            }
        }
        return count;
    }

  private:
    static constexpr std::pair<double, double> kStarts[] = {
        {0.0, 0.0}, {-0.35, -0.35}, {-0.35, 0.35}, {0.35, -0.35}, {0.35, 0.35}};
    struct Cell {
        gp_XY middle;
        Bnd_Box box;
    };
    struct Row {
        Bnd_Box box;
        std::vector<Cell> cells;
    };

    // Moves `at` to the parameters where the line meets the surface. It gives up away from the cell
    // around `middle`, because the other cells find what is there.
    bool follow(const gp_Ax2& across, const gp_XY& middle, gp_XY& at) const {
        const gp_Vec x(across.XDirection()), y(across.YDirection());
        const auto near = [](double value, double from, double step, double low, double high) {
            return std::clamp(value, std::max(low, from - step), std::min(high, from + step));
        };
        int outside = 0;
        for (int i = 0; i < 20 && outside < 2; ++i) {
            gp_Pnt point;
            gp_Vec du, dv;
            surface_.D1(at.X(), at.Y(), point, du, dv);
            const gp_Vec off(across.Location(), point);
            if (std::hypot(off * x, off * y) < 1e-9) {
                return true;
            }
            const double det = (du * x) * (dv * y) - (dv * x) * (du * y);
            if (std::abs(det) < gp::Resolution()) {
                return false;
            }
            const gp_XY next = at - gp_XY((off * x) * (dv * y) - (off * y) * (dv * x),
                                          (off * y) * (du * x) - (off * x) * (du * y)) /
                                        det;
            at.SetCoord(near(next.X(), middle.X(), step_.X(), first_.X(), last_.X()),
                        near(next.Y(), middle.Y(), step_.Y(), first_.Y(), last_.Y()));
            outside = at.X() == next.X() && at.Y() == next.Y() ? 0 : outside + 1;
        }
        return false;
    }

    BRepAdaptor_Surface surface_;
    BRepTopAdaptor_FClass2d border_;
    gp_XY first_, last_, step_;
    std::vector<Row> rows_;
};

// The solids that hold a point: a ray from the point goes through their faces an odd number of
// times.
class Rays {
  public:
    void add(const TopoDS_Shape& shape) {
        Shape& added = shapes_.emplace_back();
        BRepBndLib::Add(shape, added.box, false);
        for (TopExp_Explorer ex(shape, TopAbs_FACE); ex.More(); ex.Next()) {
            const TopoDS_Face& face = TopoDS::Face(ex.Current());
            Face& part = added.faces.emplace_back();
            BRepBndLib::Add(face, part.box, false);
            if (BRepAdaptor_Surface(face, false).GetType() > GeomAbs_Torus) {
                part.freeform = face;
                continue;
            }
            // Without the tolerance of the edges. With it, OCCT makes a new classifier of the face
            // for each hit outside of it, and a hit near an edge counts for two faces.
            part.hits = new IntCurvesFace_Intersector(face, Precision::Confusion(), true, false);
        }
    }
    bool have(const gp_Lin& ray) const {
        return std::any_of(shapes_.begin(), shapes_.end(), [&](const Shape& shape) {
            if (shape.box.IsOut(ray.Location())) {
                return false;
            }
            int hits = 0;
            for (const Face& face : shape.faces) {
                if (face.box.IsOut(ray)) {
                    continue;
                }
                if (!face.freeform.IsNull()) {
                    if (!face.grid) {
                        face.grid = std::make_unique<FreeformFace>(face.freeform);
                    }
                    hits += face.grid->hits(ray);
                } else {
                    face.hits->Perform(ray, 0.0, Precision::Infinite());
                    hits += face.hits->IsDone() ? face.hits->NbPnt() : 0;
                }
            }
            return hits % 2 == 1;
        });
    }

  private:
    struct Face {
        Bnd_Box box;
        Handle(IntCurvesFace_Intersector) hits;
        TopoDS_Face freeform;
        // Made for the first ray that comes near the face.
        mutable std::unique_ptr<FreeformFace> grid;
    };
    struct Shape {
        Bnd_Box box;
        std::vector<Face> faces;
    };
    std::vector<Shape> shapes_;
};

// Compares the result with the operands at points on both sides of the faces that can cross.
bool pointsAgree(const SolidBoolean& boolean, double size) {
    BOPDS_DS& intersection = *boolean.intersection.PDS();
    std::set<int> faces;
    for (const BOPDS_InterfFF& pair : intersection.InterfFF()) {
        int one = 0, other = 0;
        pair.Indices(one, other);
        faces.insert({one, other});
    }
    Rays objects, tools, result;
    const auto addSolids = [](const NCollection_List<TopoDS_Shape>& shapes, Rays& rays) {
        for (const TopoDS_Shape& shape : shapes) {
            for (TopExp_Explorer ex(shape, TopAbs_SOLID); ex.More(); ex.Next()) {
                rays.add(ex.Current());
            }
        }
    };
    addSolids(boolean.objects, objects);
    addSolids(boolean.tools, tools);
    result.add(boolean.result);

    // A ray can be wrong where it goes along a face or through an edge, so a fault counts only when
    // each of these directions shows it.
    const gp_Dir directions[] = {{0.36, 0.48, 0.8}, {-0.71, 0.31, 0.63}, {0.22, -0.87, 0.44}};
    const auto isRight = [&](const gp_Pnt& point) {
        return std::any_of(std::begin(directions), std::end(directions), [&](const gp_Dir& to) {
            const gp_Lin ray(point, to);
            try {
                const bool inObject = objects.have(ray), inTool = tools.have(ray);
                const bool expected = boolean.operation == BOPAlgo_FUSE     ? inObject || inTool
                                      : boolean.operation == BOPAlgo_COMMON ? inObject && inTool
                                                                            : inObject && !inTool;
                return result.have(ray) == expected;
            } catch (const Standard_Failure&) {
                // OCCT cannot follow a ray near an edge that has no length.
                return true;
            }
        });
    };
    // Nearer to a face, a right result can differ from the operands: the boolean closes gaps up to
    // its fuzzy value and the tolerances of the operands. The tolerance of the result is no measure
    // for this, because a wrong result can have a large one.
    double tolerance = 0.0;
    for (const auto* shapes : {&boolean.objects, &boolean.tools}) {
        for (const TopoDS_Shape& shape : *shapes) {
            for (const TopAbs_ShapeEnum type : {TopAbs_FACE, TopAbs_EDGE, TopAbs_VERTEX}) {
                tolerance = std::max(tolerance, BRep_Tool::MaxTolerance(shape, type));
            }
        }
    }
    const double gap = boolean.intersection.FuzzyValue() + 2.0 * tolerance;
    const double distance = std::max(1e-4 * size, 2.0 * gap);

    const int steps = std::clamp(static_cast<int>(std::sqrt(200.0 / (faces.size() + 1))), 2, 10);
    const int most = 2 * steps * steps * static_cast<int>(faces.size());
    int points = 0, faults = 0;
    for (const int index : faces) {
        const TopoDS_Face& face = TopoDS::Face(intersection.Shape(index));
        const BRepAdaptor_Surface surface(face, false);
        const BRepTopAdaptor_FClass2d border(face, Precision::PConfusion());
        double uMin = 0.0, uMax = 0.0, vMin = 0.0, vMax = 0.0;
        BRepTools::UVBounds(face, uMin, uMax, vMin, vMax);
        for (int i = 0; i < steps * steps; ++i) {
            const double u = uMin + (uMax - uMin) * (i % steps + 0.47) / steps;
            const double v = vMin + (vMax - vMin) * (i / steps + 0.53) / steps;
            gp_Pnt point;
            gp_Vec du, dv;
            surface.D1(u, v, point, du, dv);
            const gp_Vec normal = du.Crossed(dv);
            if (border.Perform({u, v}) != TopAbs_IN || normal.Magnitude() < gp::Resolution()) {
                continue;
            }
            for (const double side : {-distance, distance}) {
                ++points;
                faults += !isRight(point.Translated(normal.Normalized() * side));
            }
            if (faults > 2 + most / 1000) {
                return false;
            }
        }
    }
    return faults <= 2 + points / 1000;
}

} // namespace

bool occtwasm::isOutside(const TopoDS_Shape& shape, const gp_Pnt& point) {
    // A boolean gives a compound, also around one solid.
    TopExp_Explorer solids(shape, TopAbs_SOLID);
    if (!solids.More() || TopExp_Explorer(shape, TopAbs_FACE, TopAbs_SOLID).More()) {
        return false;
    }
    const TopoDS_Shape solid = solids.Current();
    solids.Next();
    if (solids.More()) {
        return false;
    }
    bool isFreeform = false;
    for (TopExp_Explorer ex(solid, TopAbs_FACE); ex.More(); ex.Next()) {
        const TopAbs_Orientation side = ex.Current().Orientation();
        const GeomAbs_SurfaceType type =
            BRepAdaptor_Surface(TopoDS::Face(ex.Current()), false).GetType();
        // A face within the solid adds a hit, and the box of a tilted torus is too small for a ray.
        if (side == TopAbs_INTERNAL || side == TopAbs_EXTERNAL || type == GeomAbs_Torus) {
            return false;
        }
        isFreeform = isFreeform || type > GeomAbs_Torus;
    }
    if (!isFreeform) {
        return false;
    }
    // A reversed solid holds all that is around it.
    BRepClass3d_SolidClassifier around(solid);
    around.PerformInfinitePoint(Precision::Confusion());
    if (around.State() != TopAbs_OUT) {
        return false;
    }

    Rays rays;
    rays.add(solid);
    const gp_Dir directions[] = {{0.36, 0.48, 0.8},     {-0.71, 0.31, 0.63}, {0.22, -0.87, 0.44},
                                 {-0.43, -0.52, -0.74}, {0.81, 0.21, -0.55}, {-0.33, 0.67, -0.66},
                                 {0.91, -0.37, 0.19}};
    int margin = 0;
    for (const gp_Dir& to : directions) {
        try {
            margin += rays.have(gp_Lin(point, to)) ? -1 : 1;
        } catch (const Standard_Failure&) { // no answer from this ray
        }
        if (std::abs(margin) == 3) {
            break;
        }
    }
    return margin == 3;
}

bool losesCrossing(BOPDS_DS& intersection, const TopoDS_Shape& result) {
    NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher> edges;
    TopExp::MapShapes(result, TopAbs_EDGE, edges);
    for (const BOPDS_InterfFF& pair : intersection.InterfFF()) {
        for (const BOPDS_Curve& curve : pair.Curves()) {
            for (const Handle(BOPDS_PaveBlock) & block : curve.PaveBlocks()) {
                int edge = -1;
                if (!intersection.RealPaveBlock(block)->HasEdge(edge) ||
                    !edges.Contains(intersection.Shape(edge))) {
                    return true;
                }
            }
        }
    }
    return false;
}

bool hasWrongExtent(const SolidBoolean& boolean) {
    const BOPDS_DS& found = *boolean.intersection.PDS();
    Bnd_Box object, tool, result;
    for (int i = 0; i < found.NbSourceShapes(); ++i) {
        if (const BOPDS_ShapeInfo& info = found.ShapeInfo(i); info.ShapeType() == TopAbs_FACE) {
            (found.Rank(i) < boolean.objects.Extent() ? object : tool).Add(info.Box());
        }
    }
    if (object.IsVoid() || tool.IsVoid()) {
        return false;
    }
    for (TopExp_Explorer face(boolean.result, TopAbs_FACE); face.More(); face.Next()) {
        if (const int index = found.Index(face.Current()); index >= 0) {
            result.Add(found.ShapeInfo(index).Box());
        } else {
            BRepBndLib::Add(face.Current(), result, false);
        }
    }

    // How far a box goes to each of the six sides.
    const auto reach = [](const Bnd_Box& box) {
        std::array<double, 6> sides;
        sides.fill(-Precision::Infinite());
        if (!box.IsVoid()) {
            box.Get(sides[0], sides[1], sides[2], sides[3], sides[4], sides[5]);
            std::for_each_n(sides.begin(), 3, [](double& low) { low = -low; });
        }
        return sides;
    };
    // The box of a freeform face can be larger than the face, so the boxes agree only roughly.
    const auto [small, large] = std::minmax({object.SquareExtent(), tool.SquareExtent()});
    const double slack = 0.1 * std::sqrt(small) + 0.01 * std::sqrt(large);
    const auto objects = reach(object), tools = reach(tool), results = reach(result);
    for (size_t i = 0; i < results.size(); ++i) {
        const double least = boolean.operation == BOPAlgo_FUSE ? std::max(objects[i], tools[i])
                             : boolean.operation == BOPAlgo_CUT && objects[i] > tools[i] + slack
                                 ? objects[i]
                                 : -Precision::Infinite();
        const double most = boolean.operation == BOPAlgo_COMMON ? std::min(objects[i], tools[i])
                                                                : Precision::Infinite();
        if (results[i] < least - slack || results[i] > most + slack) {
            return true;
        }
    }
    return false;
}

bool canMissCurve(BOPDS_DS& intersection) {
    const auto typeOf = [&intersection](int face) {
        return BRepAdaptor_Surface(TopoDS::Face(intersection.Shape(face)), false).GetType();
    };
    for (const BOPDS_InterfFF& pair : intersection.InterfFF()) {
        int one = 0, other = 0;
        pair.Indices(one, other);
        const auto [simpler, freer] = std::minmax({typeOf(one), typeOf(other)});
        if (simpler != GeomAbs_Plane && freer >= GeomAbs_Torus) {
            return true;
        }
    }
    return false;
}

bool agreesWithOperands(const SolidBoolean& boolean) {
    double size = std::numeric_limits<double>::infinity();
    for (const auto* shapes : {&boolean.objects, &boolean.tools}) {
        for (const TopoDS_Shape& shape : *shapes) {
            Bnd_Box box;
            BRepBndLib::Add(shape, box, false);
            if (box.IsVoid() || box.IsOpen() || !TopExp_Explorer(shape, TopAbs_SOLID).More() ||
                TopExp_Explorer(shape, TopAbs_FACE, TopAbs_SOLID).More()) {
                return true;
            }
            size = std::min(size, std::sqrt(box.SquareExtent()));
        }
    }
    if (pointsAgree(boolean, size)) {
        return true;
    }
    // A solid that is inside out holds the points that the rays find outside.
    for (const auto* shapes : {&boolean.objects, &boolean.tools}) {
        for (const TopoDS_Shape& shape : *shapes) {
            for (TopExp_Explorer solid(shape, TopAbs_SOLID); solid.More(); solid.Next()) {
                if (BOPTools_AlgoTools::IsInvertedSolid(TopoDS::Solid(solid.Current()))) {
                    return true;
                }
            }
        }
    }
    return false;
}

bool hasOpenCurve(const BOPDS_DS& intersection) {
    const auto merged = [&](int vertex) {
        int same = vertex;
        return intersection.HasShapeSD(vertex, same) ? same : vertex;
    };
    // The ends of the curves, and if another edge continues from there on one of the faces.
    std::unordered_map<int, bool> ends;
    for (int i = 0; i < intersection.NbSourceShapes(); ++i) {
        const BOPDS_ShapeInfo& info = intersection.ShapeInfo(i);
        if (info.ShapeType() != TopAbs_FACE || !info.HasReference()) {
            continue;
        }
        const BOPDS_FaceInfo& parts = intersection.FaceInfo(i);
        if (parts.PaveBlocksSc().IsEmpty()) {
            continue;
        }
        std::unordered_map<int, int> edgesAt;
        for (const auto* blocks :
             {&parts.PaveBlocksOn(), &parts.PaveBlocksIn(), &parts.PaveBlocksSc()}) {
            for (const Handle(BOPDS_PaveBlock) & block : *blocks) {
                ++edgesAt[merged(block->Pave1().Index())];
                ++edgesAt[merged(block->Pave2().Index())];
            }
        }
        // An edge that nothing crosses has no blocks.
        for (TopExp_Explorer edges(info.Shape(), TopAbs_EDGE); edges.More(); edges.Next()) {
            const int edge = intersection.Index(edges.Current());
            if (edge >= 0 && !intersection.ShapeInfo(edge).HasReference()) {
                for (const int vertex : intersection.ShapeInfo(edge).SubShapes()) {
                    ++edgesAt[merged(vertex)];
                }
            }
        }
        for (const Handle(BOPDS_PaveBlock) & block : parts.PaveBlocksSc()) {
            for (const int end : {block->Pave1().Index(), block->Pave2().Index()}) {
                ends[merged(end)] |= edgesAt[merged(end)] > 1;
            }
        }
    }
    return std::any_of(ends.begin(), ends.end(), [](const auto& end) { return !end.second; });
}

double smallestSize(const NCollection_List<TopoDS_Shape>& shapes) {
    double smallest = std::numeric_limits<double>::infinity();
    for (const TopoDS_Shape& shape : shapes) {
        Bnd_Box box;
        BRepBndLib::Add(shape, box, false);
        if (!box.IsVoid() && !box.IsOpen()) {
            smallest = std::min(smallest, std::sqrt(box.SquareExtent()));
        }
    }
    return std::isfinite(smallest) ? smallest : 0.0;
}

namespace {

bool shellsAt(const TopoDS_Shape& solid, const NCollection_List<TopoDS_Shape>& openFaces,
              double thickness, double tolerance, GeomAbs_JoinType join) {
    try {
        BRepOffsetAPI_MakeThickSolid probe;
        probe.MakeThickSolidByJoin(solid, openFaces, -thickness, tolerance, BRepOffset_Skin,
                                   Standard_False, Standard_False, join);
        probe.Build();
        return probe.IsDone() && !probe.Shape().IsNull();
    } catch (const Standard_Failure&) {
        return false;
    }
}

void build(BRepAlgoAPI_BooleanOperation& op, const TopoDS_Shape& argument,
           const TopoDS_Shape& tool) {
    NCollection_List<TopoDS_Shape> arguments;
    arguments.Append(argument);
    NCollection_List<TopoDS_Shape> tools;
    tools.Append(tool);
    op.SetArguments(arguments);
    op.SetTools(tools);
    op.Build();
}

double volumeOf(const TopoDS_Shape& shape) {
    GProp_GProps props;
    volumeProperties(shape, props);
    return std::abs(props.Mass());
}

using ShapeSet = NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher>;

// The region past the plane of an open face, as a prism on that plane, when the solid does not
// reach into it and no part of the solid but the open faces touches the plane. A null shape
// otherwise.
TopoDS_Shape regionPastOpenFace(const TopoDS_Shape& solid, const ShapeSet& solidFaces,
                                const ShapeSet& solidVertices, const ShapeSet& openVertices,
                                const TopoDS_Shape& open, const gp_Pnt& middle, double reach,
                                double size, double tolerance) {
    if (open.IsNull() || open.ShapeType() != TopAbs_FACE || !solidFaces.Contains(open)) {
        return TopoDS_Shape();
    }
    const BRepAdaptor_Surface surface(TopoDS::Face(open));
    if (surface.GetType() != GeomAbs_Plane) {
        return TopoDS_Shape();
    }
    const gp_Pln plane = surface.Plane();
    // A vertex of another face on the plane means that face lies on it, or touches it. The cut
    // would then take away that face's wall, and leave a shell with a missing cap.
    for (const TopoDS_Shape& vertex : solidVertices) {
        if (!openVertices.Contains(vertex) &&
            plane.Distance(BRep_Tool::Pnt(TopoDS::Vertex(vertex))) <= tolerance) {
            return TopoDS_Shape();
        }
    }
    const gp_Dir normal = plane.Axis().Direction();
    const gp_Vec toMiddle(plane.Location(), middle);
    const gp_Pnt center = middle.Translated(gp_Vec(normal) * -toMiddle.Dot(gp_Vec(normal)));
    const TopoDS_Face base =
        BRepBuilderAPI_MakeFace(gp_Pln(center, normal), -reach, reach, -reach, reach).Face();
    // The open face has the solid behind it. The side the solid does not reach is the one to cut
    // away.
    for (const double sense : {1.0, -1.0}) {
        BRepPrimAPI_MakePrism prism(base, gp_Vec(normal) * (sense * reach));
        prism.Build();
        if (!prism.IsDone()) {
            return TopoDS_Shape();
        }
        OnCopies<BRepAlgoAPI_Common> reaches;
        build(reaches, solid, prism.Shape());
        if (!reaches.IsDone() || reaches.HasErrors()) {
            return TopoDS_Shape();
        }
        if (reaches.Shape().IsNull() || !(volumeOf(reaches.Shape()) > 1e-9 * size)) {
            return prism.Shape();
        }
    }
    return TopoDS_Shape();
}

// Where the walls of a shell grow outward, OCCT's thick-solid builder gives up at a concave edge:
// it throws, or gives back the solid as it was with a result that is not valid. The shell is also
// the offset of the solid, less the solid, less all that lies past the plane of each open face.
// That holds when every open face is a flat face of the solid, no part of the solid reaches past
// its plane, and no other face lies on it. Returns a null shape when it does not hold, and when
// OCCT fails to build the offset or a cut.
TopoDS_Shape outwardShellByCut(const TopoDS_Shape& solid,
                               const NCollection_List<TopoDS_Shape>& openFaces, double distance,
                               double tolerance, GeomAbs_JoinType join) {
    try {
        if (openFaces.IsEmpty()) {
            return TopoDS_Shape();
        }
        Bnd_Box bounds;
        BRepBndLib::Add(solid, bounds);
        if (bounds.IsVoid()) {
            return TopoDS_Shape();
        }
        const gp_Pnt lower = bounds.CornerMin();
        const gp_Pnt upper = bounds.CornerMax();
        const gp_Pnt middle((lower.X() + upper.X()) / 2, (lower.Y() + upper.Y()) / 2,
                            (lower.Z() + upper.Z()) / 2);
        const double reach = lower.Distance(upper) + distance + 1.0;
        const double size = volumeOf(solid);

        ShapeSet solidFaces;
        ShapeSet solidVertices;
        TopExp::MapShapes(solid, TopAbs_FACE, solidFaces);
        TopExp::MapShapes(solid, TopAbs_VERTEX, solidVertices);
        ShapeSet openVertices;
        for (const TopoDS_Shape& open : openFaces) {
            if (!open.IsNull()) {
                TopExp::MapShapes(open, TopAbs_VERTEX, openVertices);
            }
        }
        std::vector<TopoDS_Shape> regions;
        for (const TopoDS_Shape& open : openFaces) {
            const TopoDS_Shape region =
                regionPastOpenFace(solid, solidFaces, solidVertices, openVertices, open, middle,
                                   reach, size, tolerance);
            if (region.IsNull()) {
                return TopoDS_Shape();
            }
            regions.push_back(region);
        }

        BRepOffsetAPI_MakeOffsetShape offset;
        offset.PerformByJoin(solid, distance, tolerance, BRepOffset_Skin, Standard_False,
                             Standard_False, join);
        offset.Build();
        if (!offset.IsDone() || offset.Shape().IsNull()) {
            return TopoDS_Shape();
        }
        OnCopies<BRepAlgoAPI_Cut> skin;
        build(skin, offset.Shape(), solid);
        if (!skin.IsDone() || skin.HasErrors()) {
            return TopoDS_Shape();
        }
        TopoDS_Shape shell = skin.Shape();
        for (const TopoDS_Shape& region : regions) {
            // The faces of the skin on the solid still share its edges.
            OnCopies<BRepAlgoAPI_Cut> trimmed;
            build(trimmed, shell, region);
            if (!trimmed.IsDone() || trimmed.HasErrors()) {
                return TopoDS_Shape();
            }
            shell = trimmed.Shape();
        }
        shell = soleMember(shell);
        if (shell.IsNull() || !BRepCheck_Analyzer(shell).IsValid() || !(volumeOf(shell) > 0.0)) {
            return TopoDS_Shape();
        }
        return shell;
    } catch (const Standard_Failure&) {
        return TopoDS_Shape();
    }
}

} // namespace

void buildThickSolid(BRepOffsetAPI_MakeThickSolid& maker, const TopoDS_Shape& solid,
                     const NCollection_List<TopoDS_Shape>& openFaces, double thickness,
                     double tolerance, GeomAbs_JoinType join, const char* op) {
    std::string cause;
    try {
        maker.MakeThickSolidByJoin(solid, openFaces, -thickness, tolerance, BRepOffset_Skin,
                                   Standard_False, Standard_False, join);
        maker.Build();
        if (maker.IsDone()) {
            return;
        }
    } catch (const Standard_Failure& e) {
        cause = failureMessage(op, e);
    }
    // A shell that builds at a hundredth of the depth fails at the full depth for a feature the
    // walls do not fit in: a wall thinner than the depth, or a convex curve tighter than it.
    if (thickness > 0.0 && shellsAt(solid, openFaces, thickness * 0.01, tolerance, join)) {
        throw std::runtime_error(std::string(op) +
                                 ": operation failed, the depth is too large for this solid");
    }
    throw std::runtime_error(cause.empty() ? std::string(op) + ": operation failed" : cause);
}

TopoDS_Shape thickSolid(const TopoDS_Shape& solid, const NCollection_List<TopoDS_Shape>& openFaces,
                        double thickness, double tolerance, GeomAbs_JoinType join, const char* op) {
    const bool outward = thickness < 0.0 && !solid.IsNull() && solid.ShapeType() == TopAbs_SOLID &&
                         BRepCheck_Analyzer(solid).IsValid();
    BRepOffsetAPI_MakeThickSolid maker;
    try {
        buildThickSolid(maker, solid, openFaces, thickness, tolerance, join, op);
    } catch (const std::runtime_error&) {
        const TopoDS_Shape cut =
            outward ? outwardShellByCut(solid, openFaces, -thickness, tolerance, join)
                    : TopoDS_Shape();
        if (cut.IsNull()) {
            throw;
        }
        return cut;
    }
    const TopoDS_Shape& result = requireShape(maker.Shape(), op);
    if (!outward) {
        return requireInwardResult(result, solid, thickness, op);
    }
    if (BRepCheck_Analyzer(result).IsValid()) {
        return result;
    }
    const TopoDS_Shape cut = outwardShellByCut(solid, openFaces, -thickness, tolerance, join);
    if (cut.IsNull()) {
        throw std::runtime_error(std::string(op) +
                                 ": operation failed, the result is not a valid solid");
    }
    return cut;
}

// --- Face offset ---

namespace {

const char* offsetErrorText(BRepOffset_Error error) {
    switch (error) {
    case BRepOffset_BadNormalsOnGeometry:
        return ", a face has no defined normal";
    case BRepOffset_C0Geometry:
        return ", a face is not smooth (C0 geometry)";
    case BRepOffset_NotConnectedShell:
        return ", the faces are not one connected shell";
    case BRepOffset_CannotTrimEdges:
        return ", the edges cannot be trimmed";
    case BRepOffset_CannotFuseVertices:
        return ", the vertices cannot be fused";
    case BRepOffset_CannotExtentEdge:
        return ", an edge cannot be extended";
    case BRepOffset_MixedConnectivity:
        return ", an edge is partly smooth and partly sharp";
    default:
        return "";
    }
}

// The angle below which BRepOffset_MakeOffset::MakeOffsetShape treats two faces as tangent.
//
// This and requireOneDistancePerChain stay out of line. Inlined into the FaceOffset constructor,
// this code got its legacy wasm EH try boundary on either side of the angle math from one compile
// to the next, so the WASI build was not byte-for-byte repeatable.
[[gnu::noinline]] double tangentAngle(const TopoDS_Shape& solid, double others, double tolerance) {
    double tol = tolerance;
    for (TopExp_Explorer it(solid, TopAbs_VERTEX); it.More(); it.Next()) {
        tol = std::max(tol, BRep_Tool::Tolerance(TopoDS::Vertex(it.Current())));
    }
    const double coefficient =
        std::min(tol / (std::abs(others * 0.5) + Precision::Confusion()), 1.0);
    return 4.0 * std::asin(coefficient);
}

// OCCT gives all faces of a tangent chain the distance of one of them, and which one depends on
// the order of a hash map. Two faces of one chain with different distances are therefore an
// error. The chains come from the analysis that BRepOffset_MakeOffset::MakeOffsetShape does,
// with its angle; OCCT declares MakeOffset's GetAnalyse but does not define it.
[[gnu::noinline]] void requireOneDistancePerChain(const TopoDS_Shape& solid,
                                                  const std::vector<uint32_t>& faceIds,
                                                  const std::vector<TopoDS_Shape>& faces,
                                                  const std::vector<double>& distances,
                                                  double others, double tolerance, const char* op) {
    const BRepOffset_Analyse analyse(solid, tangentAngle(solid, others, tolerance));
    for (size_t i = 0; i < faces.size(); ++i) {
        TopoDS_Compound chain;
        BRep_Builder().MakeCompound(chain);
        NCollection_Map<TopoDS_Shape, TopTools_ShapeMapHasher> members;
        members.Add(faces[i]);
        analyse.AddFaces(TopoDS::Face(faces[i]), chain, members, ChFiDS_Tangential);
        for (size_t j = i + 1; j < faces.size(); ++j) {
            if (distances[j] == distances[i] || !members.Contains(faces[j])) {
                continue;
            }
            const std::string first = std::to_string(faceIds[i]);
            if (faces[j].IsSame(faces[i])) {
                throw std::runtime_error(std::string(op) + ": face " + first +
                                         " is given twice with different distances");
            }
            throw std::runtime_error(std::string(op) + ": faces " + first + " and " +
                                     std::to_string(faceIds[j]) +
                                     " are in one tangent chain and need the same distance");
        }
    }
}

} // namespace

FaceOffset::FaceOffset(const TopoDS_Shape& solid, const std::vector<uint32_t>& faceIds,
                       const std::vector<TopoDS_Shape>& faces, const std::vector<double>& distances,
                       double others, double tolerance, const char* op) {
    const std::string prefix = std::string(op) + ": ";
    if (solid.IsNull() || solid.ShapeType() != TopAbs_SOLID) {
        throw std::runtime_error(prefix + "the shape is not a solid");
    }
    if (faces.empty()) {
        throw std::runtime_error(prefix + "no faces given");
    }
    if (faceIds.size() != faces.size() || distances.size() != faces.size()) {
        throw std::runtime_error(prefix + "distances need one entry per face");
    }
    if (!std::isfinite(others)) {
        throw std::runtime_error(prefix + "the distance of the other faces is not finite");
    }
    if (!std::isfinite(tolerance) || !(tolerance > 0.0)) {
        throw std::runtime_error(prefix + "the tolerance must be a positive number");
    }
    NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher> solidFaces;
    TopExp::MapShapes(solid, TopAbs_FACE, solidFaces);
    double lowest = others;
    double highest = others;
    for (size_t i = 0; i < faces.size(); ++i) {
        const TopoDS_Shape& face = faces[i];
        // BRepOffset_MakeOffset ignores a face that is not on the shape, with no error.
        if (face.IsNull() || face.ShapeType() != TopAbs_FACE || !solidFaces.Contains(face)) {
            throw std::runtime_error(prefix + "face " + std::to_string(faceIds[i]) +
                                     " is not a face of the solid");
        }
        if (!std::isfinite(distances[i])) {
            throw std::runtime_error(prefix + "the distance of face " + std::to_string(faceIds[i]) +
                                     " is not finite");
        }
        lowest = std::min(lowest, distances[i]);
        highest = std::max(highest, distances[i]);
    }
    if (lowest == 0.0 && highest == 0.0) {
        myShape = solid;
        Done();
        return;
    }
    requireOneDistancePerChain(solid, faceIds, faces, distances, others, tolerance, op);
    offset_ = std::make_unique<BRepOffset_MakeOffset>();
    offset_->Initialize(solid, others, tolerance, BRepOffset_Skin, false, false,
                        GeomAbs_Intersection);
    for (size_t i = 0; i < faces.size(); ++i) {
        offset_->SetOffsetOnFace(TopoDS::Face(faces[i]), distances[i]);
    }
    offset_->MakeOffsetShape();
    if (!offset_->IsDone()) {
        throw std::runtime_error(prefix + "operation failed" + offsetErrorText(offset_->Error()));
    }
    // OCCT builds nothing when an inward move goes past the faces across the solid.
    const TopoDS_Shape& built = offset_->Shape();
    if (highest <= 0.0 && (built.IsNull() || (built.ShapeType() == TopAbs_COMPOUND &&
                                              !TopoDS_Iterator(built).More()))) {
        throw std::runtime_error(prefix + "operation failed, nothing is left of the solid");
    }
    const TopoDS_Shape result = soleMember(requireShape(built, op));
    if (result.ShapeType() != TopAbs_SOLID) {
        throw std::runtime_error(prefix + "operation failed, the result is not a closed solid");
    }
    myShape = requireInwardResult(result, solid, highest <= 0.0 ? -lowest : 0.0, op);
    Done();
}

FaceOffset::~FaceOffset() = default;

const NCollection_List<TopoDS_Shape>& FaceOffset::Generated(const TopoDS_Shape& shape) {
    if (offset_ != nullptr) {
        return offset_->Generated(shape);
    }
    myGenerated.Clear();
    return myGenerated;
}

const NCollection_List<TopoDS_Shape>& FaceOffset::Modified(const TopoDS_Shape& shape) {
    if (offset_ != nullptr) {
        return offset_->Modified(shape);
    }
    myGenerated.Clear();
    return myGenerated;
}

bool FaceOffset::IsDeleted(const TopoDS_Shape& shape) {
    return offset_ != nullptr && offset_->IsDeleted(shape);
}

// --- Stretch ---

namespace {

// The largest angle, in radians, between the direction of a stretch and a face or edge that the
// stretch makes longer or shorter.
constexpr double kStretchAngle = 1e-6;

Handle(Geom_Surface) basisSurface(Handle(Geom_Surface) surface) {
    while (!surface.IsNull() && surface->IsKind(STANDARD_TYPE(Geom_RectangularTrimmedSurface)))
        surface = occ::down_cast<Geom_RectangularTrimmedSurface>(surface)->BasisSurface();
    return surface;
}

Handle(Geom_Curve) basisCurve(Handle(Geom_Curve) curve) {
    while (!curve.IsNull() && curve->IsKind(STANDARD_TYPE(Geom_TrimmedCurve)))
        curve = occ::down_cast<Geom_TrimmedCurve>(curve)->BasisCurve();
    return curve;
}

Handle(Geom2d_Curve) basisCurve2d(Handle(Geom2d_Curve) curve) {
    while (!curve.IsNull() && curve->IsKind(STANDARD_TYPE(Geom2d_TrimmedCurve)))
        curve = occ::down_cast<Geom2d_TrimmedCurve>(curve)->BasisCurve();
    return curve;
}

// The (u, v) step that moves a point of `surface` by `step`, both in the surface's own frame.
// False when that move does not take the surface onto itself.
bool slideStep(const Handle(Geom_Surface) & surface, const gp_Vec& step, double angular,
               gp_Vec2d& uv) {
    const gp_Dir along(step);
    if (const auto plane = occ::down_cast<Geom_Plane>(surface)) {
        const gp_Ax3& frame = plane->Position();
        if (!frame.Direction().IsNormal(along, angular))
            return false;
        uv.SetCoord(step.Dot(gp_Vec(frame.XDirection())), step.Dot(gp_Vec(frame.YDirection())));
        return true;
    }
    if (const auto cylinder = occ::down_cast<Geom_CylindricalSurface>(surface)) {
        const gp_Dir& axis = cylinder->Position().Direction();
        if (!axis.IsParallel(along, angular))
            return false;
        uv.SetCoord(0.0, step.Dot(gp_Vec(axis)));
        return true;
    }
    if (const auto extrusion = occ::down_cast<Geom_SurfaceOfLinearExtrusion>(surface)) {
        const gp_Dir& direction = extrusion->Direction();
        if (!direction.IsParallel(along, angular))
            return false;
        uv.SetCoord(0.0, step.Dot(gp_Vec(direction)));
        return true;
    }
    return false;
}

// What a stretch does to each sub-shape. A sub-shape in no set stays where it is.
struct StretchParts {
    ShapeSet movedVertices, movedEdges, movedFaces;
    // The edges and faces that cross the plane, which get longer or shorter.
    ShapeSet longEdges, longFaces;
};

class StretchModification final : public BRepTools_Modification {
  public:
    StretchModification(const gp_Vec& step, StretchParts parts)
        : step_(step), parts_(std::move(parts)) {
        move_.SetTranslation(step);
    }

    bool NewSurface(const TopoDS_Face& face, Handle(Geom_Surface) & surface,
                    TopLoc_Location& location, double& tolerance, bool& reverseWires,
                    bool& reverseFace) override {
        if (!parts_.movedFaces.Contains(face))
            return false;
        surface = BRep_Tool::Surface(face, location);
        surface = occ::down_cast<Geom_Surface>(surface->Transformed(inFrame(location)));
        tolerance = BRep_Tool::Tolerance(face);
        reverseWires = reverseFace = false;
        return true;
    }

    bool NewCurve(const TopoDS_Edge& edge, Handle(Geom_Curve) & curve, TopLoc_Location& location,
                  double& tolerance) override {
        double first = 0, last = 0;
        const Handle(Geom_Curve) own = BRep_Tool::Curve(edge, location, first, last);
        if (own.IsNull())
            return false;
        tolerance = BRep_Tool::Tolerance(edge);
        if (parts_.movedEdges.Contains(edge)) {
            curve = occ::down_cast<Geom_Curve>(own->Transformed(inFrame(location)));
            return true;
        }
        if (!parts_.longEdges.Contains(edge))
            return false;
        // A trimmed line can end short of where the edge now ends.
        curve = basisCurve(own);
        return curve != own;
    }

    bool NewPoint(const TopoDS_Vertex& vertex, gp_Pnt& point, double& tolerance) override {
        if (!parts_.movedVertices.Contains(vertex))
            return false;
        point = BRep_Tool::Pnt(vertex).Translated(step_);
        tolerance = BRep_Tool::Tolerance(vertex);
        return true;
    }

    bool NewCurve2d(const TopoDS_Edge& edge, const TopoDS_Face& face, const TopoDS_Edge&,
                    const TopoDS_Face&, Handle(Geom2d_Curve) & curve, double& tolerance) override {
        double first = 0, last = 0;
        const Handle(Geom2d_Curve) own = BRep_Tool::CurveOnSurface(edge, face, first, last);
        if (own.IsNull())
            return false;
        tolerance = BRep_Tool::Tolerance(edge);
        if (parts_.movedFaces.Contains(face)) {
            // The surface moves with the edge, so the edge keeps its (u, v).
            curve = own;
            return true;
        }
        if (!parts_.longFaces.Contains(face))
            return false;
        if (parts_.movedEdges.Contains(edge)) {
            TopLoc_Location location;
            const Handle(Geom_Surface) surface = basisSurface(BRep_Tool::Surface(face, location));
            const gp_Vec step = step_.Transformed(location.Transformation().Inverted());
            gp_Vec2d uv;
            if (!slideStep(surface, step, kStretchAngle, uv))
                return false;
            curve = occ::down_cast<Geom2d_Curve>(own->Translated(uv));
            return true;
        }
        if (!parts_.longEdges.Contains(edge))
            return false;
        curve = basisCurve2d(own);
        return true;
    }

    bool NewParameter(const TopoDS_Vertex& vertex, const TopoDS_Edge& edge, double& parameter,
                      double& tolerance) override {
        if (!parts_.longEdges.Contains(edge) || !parts_.movedVertices.Contains(vertex))
            return false;
        TopLoc_Location location;
        double first = 0, last = 0;
        const Handle(Geom_Line) line =
            occ::down_cast<Geom_Line>(basisCurve(BRep_Tool::Curve(edge, location, first, last)));
        if (line.IsNull())
            return false;
        const gp_Pnt moved = BRep_Tool::Pnt(vertex).Translated(step_).Transformed(
            location.Transformation().Inverted());
        parameter = ElCLib::Parameter(line->Lin(), moved);
        tolerance = BRep_Tool::Tolerance(vertex);
        return true;
    }

    GeomAbs_Shape Continuity(const TopoDS_Edge& edge, const TopoDS_Face& face1,
                             const TopoDS_Face& face2, const TopoDS_Edge&, const TopoDS_Face&,
                             const TopoDS_Face&) override {
        return BRep_Tool::Continuity(edge, face1, face2);
    }

  private:
    // The move, in the frame that `location` places a surface or curve in.
    gp_Trsf inFrame(const TopLoc_Location& location) const {
        gp_Trsf trsf = location.Transformation();
        trsf.Invert();
        trsf.Multiply(move_);
        trsf.Multiply(location.Transformation());
        return trsf;
    }

    gp_Vec step_;
    gp_Trsf move_;
    StretchParts parts_;
};

// A shape measured along a direction: the height (p - origin) . normal of each vertex, and the
// range of heights of each edge and face. A range starts from BRepBndLib::Add, which can be
// larger than the shape, and is made exact only when the loose range is not enough to sort.
class StretchSurvey {
  public:
    [[gnu::noinline]] StretchSurvey(const TopoDS_Shape& shape, const gp_Pnt& origin,
                                    const gp_Dir& normal)
        : normal_(normal) {
        gp_Trsf toHeights;
        toHeights.SetTransformation(gp_Ax3(origin, normal));
        toHeights_ = TopLoc_Location(toHeights);
        TopExp::MapShapes(shape, TopAbs_VERTEX, vertices_);
        TopExp::MapShapes(shape, TopAbs_EDGE, edges_);
        TopExp::MapShapes(shape, TopAbs_FACE, faces_);
        tolerance_ = Precision::Confusion();
        heights_.reserve(static_cast<size_t>(vertices_.Extent()));
        for (int i = 1; i <= vertices_.Extent(); ++i) {
            const TopoDS_Vertex& vertex = TopoDS::Vertex(vertices_(i));
            tolerance_ = std::max(tolerance_, BRep_Tool::Tolerance(vertex));
            heights_.push_back(gp_Vec(origin, BRep_Tool::Pnt(vertex)).Dot(gp_Vec(normal)));
        }
        edgeRanges_ = looseRanges(edges_);
        faceRanges_ = looseRanges(faces_);
    }

    double tolerance() const {
        return tolerance_;
    }

    // The heights below `top` where the shape can stop being a prism, highest first, with
    // heights closer than the tolerance counted once: the vertices, and the ends of the exact
    // range of each edge and face. A curved edge or face can reach past its vertices, as a hole
    // does when its seam is not at its extreme.
    [[gnu::noinline]] std::vector<double> levelsBelow(double top) {
        std::vector<double> levels;
        auto add = [&](double height) {
            if (height < top - tolerance_)
                levels.push_back(height);
        };
        auto addRange = [&](const Range& range) {
            if (!range.empty) {
                add(range.low);
                add(range.high);
            }
        };
        for (double height : heights_)
            add(height);
        for (int i = 1; i <= edges_.Extent(); ++i)
            addRange(exact(edges_, edgeRanges_, i));
        for (int i = 1; i <= faces_.Extent(); ++i)
            addRange(exact(faces_, faceRanges_, i));
        std::sort(levels.begin(), levels.end(), std::greater<double>());
        std::vector<double> distinct;
        for (double level : levels) {
            if (distinct.empty() || distinct.back() - level > tolerance_)
                distinct.push_back(level);
        }
        return distinct;
    }

    // Sorts the sub-shapes for a cut at height `cut` and a move by `distance`. Returns an empty
    // string and fills `parts`, or returns why the shape cannot stretch there.
    [[gnu::noinline]] std::string sort(double cut, double distance, StretchParts& parts) {
        parts = StretchParts();
        // A negative move takes out the slab from `low` to `high`; a positive one opens a gap
        // at `high`.
        const double low = cut + std::min(distance, 0.0);
        const double high = cut;
        // A face or edge off the direction by this angle leaves its place by at most the
        // tolerance over the move.
        const double angular = std::min(kStretchAngle, tolerance_ / std::abs(distance));
        for (int i = 1; i <= vertices_.Extent(); ++i) {
            const double height = heights_[static_cast<size_t>(i - 1)];
            const bool fixed = height <= low + tolerance_;
            const bool moved = height >= high - tolerance_;
            if (fixed == moved) {
                return (distance < 0.0
                            ? "vertex " + std::to_string(i - 1) +
                                  " lies between the plane and its moved copy"
                            : "the plane passes through vertex " + std::to_string(i - 1));
            }
            if (moved)
                parts.movedVertices.Add(vertices_(i));
        }
        for (int i = 1; i <= faces_.Extent(); ++i) {
            const TopoDS_Face& face = TopoDS::Face(faces_(i));
            if (above(faces_, faceRanges_, i, high)) {
                parts.movedFaces.Add(face);
            } else if (!below(faces_, faceRanges_, i, low)) {
                TopLoc_Location location;
                const Handle(Geom_Surface) surface =
                    basisSurface(BRep_Tool::Surface(face, location));
                gp_Vec2d uv;
                if (surface.IsNull() ||
                    !slideStep(surface,
                               gp_Vec(normal_).Transformed(location.Transformation().Inverted()),
                               angular, uv)) {
                    return "face " + std::to_string(i - 1) +
                           " crosses the plane, and the shape is not a prism there";
                }
                parts.longFaces.Add(face);
            }
        }
        for (int i = 1; i <= edges_.Extent(); ++i) {
            const TopoDS_Edge& edge = TopoDS::Edge(edges_(i));
            TopoDS_Vertex first, last;
            TopExp::Vertices(edge, first, last);
            const bool firstMoves = parts.movedVertices.Contains(first);
            const bool lastMoves = parts.movedVertices.Contains(last);
            if (BRep_Tool::Degenerated(edge)) {
                if (firstMoves)
                    parts.movedEdges.Add(edge);
                continue;
            }
            const std::string crosses = "edge " + std::to_string(i - 1) +
                                        " crosses the plane, and the shape is not a prism there";
            if (firstMoves && lastMoves) {
                if (!above(edges_, edgeRanges_, i, high))
                    return crosses;
                parts.movedEdges.Add(edge);
                continue;
            }
            if (!firstMoves && !lastMoves) {
                if (!below(edges_, edgeRanges_, i, low))
                    return crosses;
                continue;
            }
            TopLoc_Location location;
            double from = 0, to = 0;
            const Handle(Geom_Line) line =
                occ::down_cast<Geom_Line>(basisCurve(BRep_Tool::Curve(edge, location, from, to)));
            if (line.IsNull() || !line->Lin()
                                      .Direction()
                                      .Transformed(location.Transformation())
                                      .IsParallel(normal_, angular)) {
                return crosses;
            }
            const double span =
                std::abs(heights_[static_cast<size_t>(vertices_.FindIndex(first) - 1)] -
                         heights_[static_cast<size_t>(vertices_.FindIndex(last) - 1)]);
            if (span + std::min(distance, 0.0) <= tolerance_) {
                return "the move takes out all of edge " + std::to_string(i - 1);
            }
            parts.longEdges.Add(edge);
        }
        return std::string();
    }

  private:
    struct Range {
        double low = 0.0;
        double high = 0.0;
        bool exact = false;
        bool empty = true;
    };

    std::vector<Range> looseRanges(const ShapeSet& shapes) const {
        std::vector<Range> ranges(static_cast<size_t>(shapes.Extent()));
        for (int i = 1; i <= shapes.Extent(); ++i) {
            Bnd_Box box;
            BRepBndLib::Add(shapes(i).Moved(toHeights_), box, false);
            ranges[static_cast<size_t>(i - 1)] = boxRange(box);
        }
        return ranges;
    }

    static Range boxRange(const Bnd_Box& box) {
        Range range;
        if (box.IsVoid())
            return range;
        double x0 = 0, y0 = 0, x1 = 0, y1 = 0;
        box.Get(x0, y0, range.low, x1, y1, range.high);
        range.empty = false;
        return range;
    }

    Range& exact(const ShapeSet& shapes, std::vector<Range>& ranges, int i) {
        Range& range = ranges[static_cast<size_t>(i - 1)];
        if (!range.exact) {
            Bnd_Box box;
            addPreciseBounds(shapes(i).Moved(toHeights_), box, false);
            range = boxRange(box);
            range.exact = true;
        }
        return range;
    }

    bool above(const ShapeSet& shapes, std::vector<Range>& ranges, int i, double height) {
        return ranges[static_cast<size_t>(i - 1)].low >= height - tolerance_ ||
               exact(shapes, ranges, i).low >= height - tolerance_;
    }

    bool below(const ShapeSet& shapes, std::vector<Range>& ranges, int i, double height) {
        return ranges[static_cast<size_t>(i - 1)].high <= height + tolerance_ ||
               exact(shapes, ranges, i).high <= height + tolerance_;
    }

    gp_Dir normal_;
    TopLoc_Location toHeights_;
    ShapeSet vertices_, edges_, faces_;
    double tolerance_ = 0.0;
    std::vector<double> heights_;
    std::vector<Range> edgeRanges_, faceRanges_;
};

std::string faceText(uint32_t faceId) {
    return "face " + std::to_string(faceId);
}

std::string lengthText(double length) {
    std::ostringstream out;
    out << std::setprecision(6) << length;
    return out.str();
}

} // namespace

Stretch::Stretch(const TopoDS_Shape& shape, const gp_Pnt& origin, const gp_Vec& normal,
                 double distance, const char* op) {
    const std::string prefix = std::string(op) + ": ";
    if (shape.IsNull()) {
        throw std::runtime_error(prefix + "the shape is null");
    }
    if (!std::isfinite(origin.X()) || !std::isfinite(origin.Y()) || !std::isfinite(origin.Z()) ||
        !std::isfinite(normal.X()) || !std::isfinite(normal.Y()) || !std::isfinite(normal.Z())) {
        throw std::runtime_error(prefix + "the plane is not finite");
    }
    if (normal.Magnitude() <= gp::Resolution()) {
        throw std::runtime_error(prefix + "the normal has no length");
    }
    if (!std::isfinite(distance)) {
        throw std::runtime_error(prefix + "the distance is not finite");
    }
    if (distance == 0.0) {
        myShape = shape;
        Done();
        return;
    }
    const gp_Dir direction(normal);
    StretchSurvey survey(shape, origin, direction);
    StretchParts parts;
    const std::string why = survey.sort(0.0, distance, parts);
    if (!why.empty()) {
        throw std::runtime_error(prefix + why);
    }
    DoModif(shape, new StretchModification(gp_Vec(direction) * distance, std::move(parts)));
    if (!BRepCheck_Analyzer(myShape).IsValid() && BRepCheck_Analyzer(shape).IsValid()) {
        throw std::runtime_error(prefix + "the result is not a valid shape");
    }
    moved_ = true;
}

Stretch::Stretch(const TopoDS_Shape& shape, const TopoDS_Shape& face, uint32_t faceId,
                 double distance, const char* op) {
    const std::string prefix = std::string(op) + ": ";
    if (shape.IsNull()) {
        throw std::runtime_error(prefix + "the shape is null");
    }
    ShapeSet faces;
    TopExp::MapShapes(shape, TopAbs_FACE, faces);
    const int at = face.IsNull() ? 0 : faces.FindIndex(face);
    if (at == 0) {
        throw std::runtime_error(prefix + faceText(faceId) + " is not a face of the shape");
    }
    // The face as the shape holds it, so that its orientation gives the outward side.
    const TopoDS_Face& held = TopoDS::Face(faces(at));
    TopLoc_Location location;
    const Handle(Geom_Plane) plane =
        occ::down_cast<Geom_Plane>(basisSurface(BRep_Tool::Surface(held, location)));
    if (plane.IsNull()) {
        throw std::runtime_error(prefix + faceText(faceId) + " is not planar");
    }
    if (!std::isfinite(distance)) {
        throw std::runtime_error(prefix + "the distance is not finite");
    }
    if (distance == 0.0) {
        myShape = shape;
        Done();
        return;
    }
    const gp_Ax3& frame = plane->Position();
    gp_Dir outward = frame.XDirection().Crossed(frame.YDirection());
    outward.Transform(location.Transformation());
    if (held.Orientation() == TopAbs_REVERSED)
        outward.Reverse();
    const gp_Pnt origin = frame.Location().Transformed(location.Transformation());

    StretchSurvey survey(shape, origin, outward);
    const double tolerance = survey.tolerance();
    std::vector<double> levels = survey.levelsBelow(0.0);
    levels.insert(levels.begin(), 0.0);
    double longestShort = 0.0;
    StretchParts parts;
    for (size_t k = 0; k + 1 < levels.size(); ++k) {
        const double top = levels[k];
        const double bottom = levels[k + 1];
        std::vector<double> cuts;
        if (distance > 0.0) {
            cuts.push_back((top + bottom) / 2.0);
        } else if (top - bottom > tolerance - distance) {
            // The slab can sit at either end of the section; the result is the same when the
            // whole section is a prism, but an edge that bulges into one end can block that end.
            cuts.push_back(top);
            cuts.push_back(bottom - distance);
        } else {
            // Too short for the move. Note its length if all but its ends is a prism.
            if (top - bottom > 3.0 * tolerance &&
                survey.sort(top, bottom - top + 2.0 * tolerance, parts).empty()) {
                longestShort = std::max(longestShort, top - bottom);
            }
            continue;
        }
        for (double cut : cuts) {
            if (survey.sort(cut, distance, parts).empty()) {
                DoModif(shape,
                        new StretchModification(gp_Vec(outward) * distance, std::move(parts)));
                if (!BRepCheck_Analyzer(myShape).IsValid() && BRepCheck_Analyzer(shape).IsValid()) {
                    throw std::runtime_error(prefix + "the result is not a valid shape");
                }
                moved_ = true;
                return;
            }
        }
    }
    if (longestShort > 0.0) {
        throw std::runtime_error(prefix + "the distance is longer than the prism section behind " +
                                 faceText(faceId) + ", which is " + lengthText(longestShort) +
                                 " long");
    }
    throw std::runtime_error(prefix + "no section behind " + faceText(faceId) +
                             " is a prism along its normal");
}

const NCollection_List<TopoDS_Shape>& Stretch::Modified(const TopoDS_Shape& shape) {
    if (moved_) {
        return BRepBuilderAPI_ModifyShape::Modified(shape);
    }
    myGenerated.Clear();
    return myGenerated;
}

// --- Concave fillet ---

namespace {

using ShapeAncestors = NCollection_IndexedDataMap<TopoDS_Shape, NCollection_List<TopoDS_Shape>,
                                                  TopTools_ShapeMapHasher>;

// The edges that meet one after another, in order, and where an open run starts and ends.
struct CoveChain {
    std::vector<TopoDS_Edge> edges;
    bool closed = false;
    TopoDS_Vertex start;
    TopoDS_Vertex end;
};

// The direction an edge's curve leaves its end at `vertex`, away from the edge.
gp_Dir outwardTangent(const TopoDS_Edge& edge, const TopoDS_Vertex& vertex,
                      const std::string& subject) {
    const BRepAdaptor_Curve curve(edge);
    const double at = BRep_Tool::Parameter(vertex, edge);
    gp_Pnt point;
    gp_Vec along;
    curve.D1(at, point, along);
    if (along.Magnitude() <= gp::Resolution()) {
        throw std::runtime_error(subject + " has no direction where the scoop would end");
    }
    if (std::abs(at - curve.FirstParameter()) < std::abs(at - curve.LastParameter())) {
        along.Reverse();
    }
    return gp_Dir(along);
}

const char* const kCrossesItself =
    "filletConcave: the scoop would cross itself. The radius is wider than a bend of an edge, "
    "two parts of the chain lie closer than twice the radius, or an edge is too short for the "
    "corners at its ends";

// Whether the edge turns a corner inside it, or where it closes: a round tube cannot follow one.
bool hasCorner(const TopoDS_Edge& edge) {
    const BRepAdaptor_Curve curve(edge);
    if (curve.NbIntervals(GeomAbs_C1) > 1) {
        return true;
    }
    TopoDS_Vertex first;
    TopoDS_Vertex last;
    TopExp::Vertices(edge, first, last, Standard_True);
    if (!first.IsSame(last)) {
        return false;
    }
    gp_Pnt point;
    gp_Vec start;
    gp_Vec end;
    curve.D1(curve.FirstParameter(), point, start);
    curve.D1(curve.LastParameter(), point, end);
    return start.Magnitude() > gp::Resolution() && end.Magnitude() > gp::Resolution() &&
           start.Angle(end) > 1e-4;
}

// The largest curvature along the edge, from samples along it.
double maxCurvature(const TopoDS_Edge& edge) {
    const BRepAdaptor_Curve curve(edge);
    BRepLProp_CLProps properties(curve, 2, Precision::Confusion());
    constexpr int samples = 64;
    double widest = 0.0;
    for (int i = 0; i <= samples; ++i) {
        properties.SetParameter(curve.FirstParameter() +
                                (curve.LastParameter() - curve.FirstParameter()) * i / samples);
        if (properties.IsTangentDefined()) {
            widest = std::max(widest, properties.Curvature());
        }
    }
    return widest;
}

// Splits the edges into chains. Two edges that meet alone at a vertex are one chain;
// at a vertex where three or more meet, each edge ends.
std::vector<CoveChain> coveChains(const std::vector<TopoDS_Edge>& edges) {
    std::vector<std::pair<TopoDS_Vertex, TopoDS_Vertex>> ends(edges.size());
    std::unordered_map<TopoDS_Shape, std::vector<size_t>, TopTools_ShapeMapHasher,
                       TopTools_ShapeMapHasher>
        meeting;
    for (size_t i = 0; i < edges.size(); ++i) {
        TopExp::Vertices(edges[i], ends[i].first, ends[i].second, Standard_True);
        if (!ends[i].first.IsSame(ends[i].second)) {
            meeting[ends[i].first].push_back(i);
            meeting[ends[i].second].push_back(i);
        }
    }
    const auto joined = [&](const TopoDS_Vertex& vertex) {
        const auto found = meeting.find(vertex);
        return found != meeting.end() && found->second.size() == 2;
    };
    const auto other = [&](size_t edge, const TopoDS_Vertex& vertex) {
        const auto& pair = meeting.at(vertex);
        return pair[0] == edge ? pair[1] : pair[0];
    };

    std::vector<CoveChain> chains;
    std::vector<bool> used(edges.size(), false);
    // Walks on from `edge`, which is entered at `entry`.
    const auto walk = [&](size_t edge, TopoDS_Vertex entry, bool loop) {
        CoveChain chain;
        chain.start = entry;
        while (true) {
            used[edge] = true;
            chain.edges.push_back(ends[edge].first.IsSame(entry)
                                      ? edges[edge]
                                      : TopoDS::Edge(edges[edge].Reversed()));
            const TopoDS_Vertex exit =
                ends[edge].first.IsSame(entry) ? ends[edge].second : ends[edge].first;
            if (!joined(exit)) {
                chain.end = exit;
                break;
            }
            const size_t next = other(edge, exit);
            if (used[next]) {
                chain.closed = loop;
                chain.end = exit;
                break;
            }
            edge = next;
            entry = exit;
        }
        chain.closed = chain.closed || chain.start.IsSame(chain.end);
        return chain;
    };
    for (size_t i = 0; i < edges.size(); ++i) {
        if (!used[i] && ends[i].first.IsSame(ends[i].second)) {
            used[i] = true;
            CoveChain chain;
            chain.edges.push_back(edges[i]);
            chain.closed = true;
            chains.push_back(chain);
        }
    }
    for (size_t i = 0; i < edges.size(); ++i) {
        if (used[i]) {
            continue;
        }
        for (const TopoDS_Vertex& vertex : {ends[i].first, ends[i].second}) {
            if (!joined(vertex)) {
                chains.push_back(walk(i, vertex, false));
                break;
            }
        }
    }
    for (size_t i = 0; i < edges.size(); ++i) {
        if (!used[i]) {
            chains.push_back(walk(i, ends[i].first, true));
        }
    }
    return chains;
}

// How far a face may lean away from square to the edge, as the cosine of the angle between its
// normal and the edge, and still end a scoop. Below it the scoop would run on for over 20 radii.
constexpr double kMinEndAlignment = 0.05;

// The flat face that a scoop ending at `vertex` runs on to, or none: the one face at the
// vertex that is not beside the edge, if the edge meets it at a slant.
bool coveEndFace(const ShapeAncestors& edgeFaces, const ShapeAncestors& vertexFaces,
                 const TopoDS_Edge& edge, const TopoDS_Vertex& vertex, const gp_Dir& outward,
                 TopoDS_Face& face, double& alignment) {
    if (!edgeFaces.Contains(edge) || !vertexFaces.Contains(vertex)) {
        return false;
    }
    TopoDS_Face found;
    for (const TopoDS_Shape& face : vertexFaces.FindFromKey(vertex)) {
        bool beside = false;
        for (const TopoDS_Shape& next : edgeFaces.FindFromKey(edge)) {
            beside = beside || face.IsSame(next);
        }
        if (beside) {
            continue;
        }
        if (!found.IsNull() && !found.IsSame(face)) {
            return false;
        }
        found = TopoDS::Face(face);
    }
    if (found.IsNull()) {
        return false;
    }
    const BRepAdaptor_Surface surface(found);
    if (surface.GetType() != GeomAbs_Plane) {
        return false;
    }
    gp_Dir normal = surface.Plane().Axis().Direction();
    if (found.Orientation() == TopAbs_REVERSED) {
        normal.Reverse();
    }
    // The edge runs into the face from inside the solid when the face looks along the edge's way
    // out. A face that looks back at the edge is a wall that rises from its end, with solid past
    // it, and one within a few degrees of the edge is no end to it. Both leave a square end.
    alignment = normal.Dot(outward);
    if (alignment < kMinEndAlignment) {
        return false;
    }
    face = found;
    return true;
}

} // namespace

TopoDS_Shape coveEdges(const TopoDS_Shape& given, const std::vector<TopoDS_Shape>& selected,
                       double radius) {
    const TopoDS_Shape source = soleMember(given);
    if (source.IsNull() || source.ShapeType() != TopAbs_SOLID) {
        throw std::runtime_error("filletConcave: the shape must be a solid");
    }
    if (!(radius > 0.0) || !std::isfinite(radius)) {
        throw std::runtime_error("filletConcave: the radius must be a positive number");
    }
    if (radius <= Precision::Confusion()) {
        throw std::runtime_error("filletConcave: the radius is too small");
    }
    if (radius > std::numeric_limits<double>::max() / 64.0) {
        throw std::runtime_error("filletConcave: the radius is too large");
    }
    if (selected.empty()) {
        throw std::runtime_error("filletConcave: no edges");
    }
    // The sweep takes its spine from the solid's own edges and writes tolerances into them.
    BRepBuilderAPI_Copy copier(source);
    const TopoDS_Shape solid = copier.Shape();
    NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher> sourceEdges;
    TopExp::MapShapes(source, TopAbs_EDGE, sourceEdges);
    ShapeAncestors edgeFaces;
    ShapeAncestors vertexFaces;
    TopExp::MapShapesAndAncestors(solid, TopAbs_EDGE, TopAbs_FACE, edgeFaces);
    TopExp::MapShapesAndAncestors(solid, TopAbs_VERTEX, TopAbs_FACE, vertexFaces);

    std::vector<TopoDS_Edge> edges;
    for (size_t i = 0; i < selected.size(); ++i) {
        const std::string subject = "filletConcave: edge " + std::to_string(i);
        if (selected[i].IsNull() || selected[i].ShapeType() != TopAbs_EDGE) {
            throw std::runtime_error(subject + " is not an edge");
        }
        if (!sourceEdges.Contains(selected[i])) {
            throw std::runtime_error(subject + " is not an edge of the solid");
        }
        const TopoDS_Shape copied = copier.ModifiedShape(selected[i]);
        if (copied.IsNull() || copied.ShapeType() != TopAbs_EDGE || !edgeFaces.Contains(copied)) {
            throw std::runtime_error(subject + " is not an edge of the solid");
        }
        const TopoDS_Edge edge = TopoDS::Edge(copied);
        double first = 0.0;
        double last = 0.0;
        if (BRep_Tool::Degenerated(edge) || BRep_Tool::Curve(edge, first, last).IsNull()) {
            throw std::runtime_error(subject + " is degenerate");
        }
        if (hasCorner(edge)) {
            throw std::runtime_error(subject +
                                     " has a corner inside it. Split it at the corner first");
        }
        std::vector<TopoDS_Shape> faces;
        for (const TopoDS_Shape& face : edgeFaces.FindFromKey(edge)) {
            if (std::none_of(faces.begin(), faces.end(),
                             [&](const TopoDS_Shape& known) { return known.IsSame(face); })) {
                faces.push_back(face);
            }
        }
        if (faces.size() != 2) {
            throw std::runtime_error(subject + " does not lie between two faces");
        }
        if (std::none_of(edges.begin(), edges.end(),
                         [&](const TopoDS_Edge& known) { return known.IsSame(edge); })) {
            edges.push_back(edge);
        }
    }

    // The scoop of an open end may run on past it, and is cut back to the face it meets.
    NCollection_List<TopoDS_Shape> tools;
    for (const CoveChain& chain : coveChains(edges)) {
        const std::string subject = "filletConcave: an edge";
        std::vector<TopoDS_Edge> path = chain.edges;
        for (const TopoDS_Edge& edge : path) {
            // A circle wider than a bend of the path sweeps a tube that folds through itself.
            if (maxCurvature(edge) * radius >= 1.0) {
                throw std::runtime_error(kCrossesItself);
            }
        }
        // The cylinders that carry the scoop on past an end, and the plane each one stops at.
        std::vector<TopoDS_Shape> runOns;
        if (!chain.closed) {
            const TopoDS_Vertex vertices[2] = {chain.start, chain.end};
            const TopoDS_Edge ending[2] = {chain.edges.front(), chain.edges.back()};
            for (int side = 0; side < 2; ++side) {
                const gp_Dir outward = outwardTangent(ending[side], vertices[side], subject);
                TopoDS_Face endFace;
                double alignment = 0.0;
                if (coveEndFace(edgeFaces, vertexFaces, ending[side], vertices[side], outward,
                                endFace, alignment)) {
                    // The rim of the circle meets the face `radius * tan(angle)` past the vertex
                    // at the farthest, where the angle lies between the face's normal and the
                    // edge. The length is that, and a margin.
                    const double tilt =
                        std::sqrt(std::max(0.0, 1.0 - alignment * alignment)) / alignment;
                    const double reach = radius * (1.0 + 1.25 * tilt);
                    // The run-on is the part of the cylinder that lies behind the end face, within
                    // the outline of the face: the face swept back along the edge.
                    const gp_Ax2 axis(BRep_Tool::Pnt(vertices[side]), outward);
                    TopoDS_Shape behind =
                        BRepPrimAPI_MakePrism(TopoDS::Face(BRepBuilderAPI_Copy(endFace).Shape()),
                                              gp_Vec(outward.Reversed().XYZ() * reach))
                            .Shape();
                    GProp_GProps behindVolume;
                    BRepGProp::VolumeProperties(behind, behindVolume);
                    if (behindVolume.Mass() < 0.0) {
                        behind.Reverse();
                    }
                    BRepAlgoAPI_Common clipped(
                        BRepPrimAPI_MakeCylinder(axis, radius, reach).Shape(), behind);
                    if (!clipped.IsDone() || clipped.HasErrors()) {
                        throw std::runtime_error(
                            "filletConcave: could not cut a scoop to its end face");
                    }
                    if (TopExp_Explorer(clipped.Shape(), TopAbs_SOLID).More()) {
                        runOns.push_back(clipped.Shape());
                    }
                }
            }
        }
        TopoDS_Vertex pathStart;
        TopoDS_Vertex pathNext;
        TopExp::Vertices(path.front(), pathStart, pathNext, Standard_True);
        const gp_Pnt origin = BRep_Tool::Pnt(pathStart);
        const gp_Dir heading = outwardTangent(path.front(), pathStart, subject).Reversed();
        BRepBuilderAPI_MakeWire spine;
        for (const TopoDS_Edge& edge : path) {
            spine.Add(edge);
        }
        if (!spine.IsDone()) {
            throw std::runtime_error("filletConcave: the edges do not make one chain");
        }
        BRepBuilderAPI_MakeEdge circle(gp_Circ(gp_Ax2(origin, heading), radius));
        BRepOffsetAPI_MakePipeShell sweep(spine.Wire());
        sweep.SetTransitionMode(BRepBuilderAPI_RightCorner);
        sweep.Add(BRepBuilderAPI_MakeWire(circle.Edge()).Wire());
        sweep.Build();
        if (!sweep.IsDone() || !sweep.MakeSolid()) {
            throw std::runtime_error("filletConcave: could not sweep a circle along the edges");
        }
        // The circle may face against the way the wire runs, which turns the tool inside out.
        TopoDS_Shape tool = sweep.Shape();
        GProp_GProps measure;
        BRepGProp::VolumeProperties(tool, measure);
        if (measure.Mass() < 0.0) {
            tool.Reverse();
        }
        // Where the radius is wider than a curve, or two parts of the chain lie closer than two
        // radii, the tube crosses itself and the cut has no well-defined inside.
        BOPAlgo_ArgumentAnalyzer analyzer;
        analyzer.SetShape1(tool);
        analyzer.ArgumentTypeMode() = false;
        analyzer.SmallEdgeMode() = false;
        analyzer.RebuildFaceMode() = false;
        analyzer.TangentMode() = false;
        analyzer.ContinuityMode() = false;
        analyzer.CurveOnSurfaceMode() = false;
        analyzer.SelfInterMode() = true;
        analyzer.Perform();
        if (analyzer.HasFaulty()) {
            throw std::runtime_error(kCrossesItself);
        }
        tools.Append(tool);
        for (const TopoDS_Shape& runOn : runOns) {
            tools.Append(runOn);
        }
    }

    NCollection_List<TopoDS_Shape> arguments;
    arguments.Append(solid);
    OnCopies<BRepAlgoAPI_Cut> cutter;
    cutter.SetArguments(arguments);
    cutter.SetTools(tools);
    cutter.SetRunParallel(true);
    cutter.Build();
    if (!cutter.IsDone() || cutter.HasErrors() || cutter.Shape().IsNull()) {
        throw std::runtime_error("filletConcave: operation failed");
    }
    // Every selected edge has solid within `radius` of it, so a cut that removes nothing is wrong.
    // A cut that touched the solid changes its faces, whatever the size of the scoop.
    GProp_GProps before;
    GProp_GProps after;
    BRepGProp::VolumeProperties(solid, before);
    BRepGProp::VolumeProperties(cutter.Shape(), after);
    if (!(cutter.HasModified() || cutter.HasDeleted()) || !(after.Mass() < before.Mass())) {
        throw std::runtime_error("filletConcave: the scoop removed nothing");
    }
    return cutter.Shape();
}

// --- STL import ---

namespace {

// The reader RWStl::ReadFile uses, which OCCT keeps private. RWStl's exported
// stream readers are no substitute: they pick ASCII by a "solid" prefix alone,
// which misreads binary files whose 80-byte header starts the same way, and
// they stop after the first solid of a multi-domain file.
class StlMeshReader : public RWStl_Reader {
  public:
    int AddNode(const gp_XYZ& point) override {
        nodes_.push_back(point);
        return static_cast<int>(nodes_.size());
    }

    void AddTriangle(int n1, int n2, int n3) override {
        triangles_.emplace_back(n1, n2, n3);
    }

    Handle(Poly_Triangulation) triangulation() const {
        if (triangles_.empty()) {
            return {};
        }
        Handle(Poly_Triangulation) mesh = new Poly_Triangulation(
            static_cast<int>(nodes_.size()), static_cast<int>(triangles_.size()), false);
        for (size_t i = 0; i < nodes_.size(); ++i) {
            mesh->SetNode(static_cast<int>(i) + 1, nodes_[i]);
        }
        for (size_t i = 0; i < triangles_.size(); ++i) {
            mesh->SetTriangle(static_cast<int>(i) + 1, triangles_[i]);
        }
        return mesh;
    }

  private:
    std::vector<gp_XYZ> nodes_;
    std::vector<Poly_Triangle> triangles_;
};

// 80-byte header + 4-byte facet count + one 50-byte facet.
constexpr size_t kStlMinBinarySize = 134;

} // namespace

TopoDS_Shape readStl(const std::string& data) {
    std::istringstream stream(data, std::ios::binary);
    StlMeshReader reader;
    // RWStl_Reader::Read without the file open: the same format probe, then
    // one pass per concatenated solid, all merged into a single mesh.
    const bool ascii = data.size() < kStlMinBinarySize || reader.IsAscii(stream, true);
    const std::streampos end(static_cast<std::streamoff>(data.size()));
    Standard_ReadLineBuffer buffer(1024);
    while (stream.good()) {
        const bool ok = ascii ? reader.ReadAscii(stream, buffer, end, Message_ProgressRange())
                              : reader.ReadBinary(stream, Message_ProgressRange());
        if (!ok) {
            break;
        }
        stream >> std::ws;
    }

    Handle(Poly_Triangulation) mesh = reader.triangulation();
    if (mesh.IsNull()) {
        return {};
    }
    BRepBuilderAPI_MakeShapeOnMesh converter(mesh);
    converter.Build();
    if (!converter.IsDone()) {
        return {};
    }
    return converter.Shape();
}

// --- In-memory files ---

namespace {

// Serves "mem://" URLs from memory, for OCCT writers that insist on a file
// name: the standalone WASI build has no filesystem. Writers may open a URL
// again for reading (the glTF writer copies its temporary .bin into the .glb).
class MemoryFileSystem : public OSD_FileSystem {
  public:
    static constexpr const char* kPrefix = "mem://";

    bool IsSupportedPath(const TCollection_AsciiString& url) const override {
        return url.StartsWith(kPrefix);
    }

    bool IsOpenIStream(const std::shared_ptr<std::istream>& stream) const override {
        return stream != nullptr;
    }

    bool IsOpenOStream(const std::shared_ptr<std::ostream>& stream) const override {
        return stream != nullptr;
    }

    std::shared_ptr<std::istream> OpenIStream(const TCollection_AsciiString& url,
                                              const std::ios_base::openmode mode,
                                              const int64_t offset,
                                              const std::shared_ptr<std::istream>&) override {
        auto file = files_.find(url.ToCString());
        if (file == files_.end()) {
            return nullptr;
        }
        auto stream = std::make_shared<std::istringstream>(file->second->str(), mode);
        if (offset >= 0) {
            stream->seekg(offset);
        }
        return stream;
    }

    std::shared_ptr<std::ostream> OpenOStream(const TCollection_AsciiString& url,
                                              const std::ios_base::openmode mode) override {
        auto stream = std::make_shared<std::ostringstream>(mode);
        files_[url.ToCString()] = stream;
        return stream;
    }

    std::shared_ptr<std::streambuf> OpenStreamBuffer(const TCollection_AsciiString&,
                                                     const std::ios_base::openmode, const int64_t,
                                                     int64_t*) override {
        return nullptr;
    }

    std::string take(const std::string& url) const {
        auto file = files_.find(url);
        if (file == files_.end()) {
            throw std::runtime_error("nothing was written to " + url);
        }
        return file->second->str();
    }

    void clear() {
        files_.clear();
    }

  private:
    std::map<std::string, std::shared_ptr<std::ostringstream>> files_;
};

MemoryFileSystem& memoryFileSystem() {
    static const Handle(MemoryFileSystem) fs = [] {
        Handle(MemoryFileSystem) created = new MemoryFileSystem();
        OSD_FileSystem::AddDefaultProtocol(created, true);
        return created;
    }();
    return *fs;
}

} // namespace

std::string writeToMemory(const char* extension,
                          const std::function<void(const TCollection_AsciiString& url)>& write) {
    MemoryFileSystem& fs = memoryFileSystem();
    struct Clear {
        MemoryFileSystem& fs;
        ~Clear() {
            fs.clear();
        }
    } clear{fs};
    const std::string url = std::string(MemoryFileSystem::kPrefix) + "export" + extension;
    write(TCollection_AsciiString(url.c_str()));
    return fs.take(url);
}

// --- Accurate measurement ---

namespace {

// Faces OCCT's fixed-order Gauss quadrature integrates exactly enough: an
// elementary surface bounded by conic pcurves. Anything else (BSpline/Bezier
// surfaces, or a plane trimmed by a BSpline curve) can be off by percent.
bool isElementarySurface(GeomAbs_SurfaceType type) {
    switch (type) {
    case GeomAbs_Plane:
    case GeomAbs_Cylinder:
    case GeomAbs_Cone:
    case GeomAbs_Sphere:
    case GeomAbs_Torus:
        return true;
    default:
        return false;
    }
}

bool isConic2d(GeomAbs_CurveType type) {
    switch (type) {
    case GeomAbs_Line:
    case GeomAbs_Circle:
    case GeomAbs_Ellipse:
    case GeomAbs_Hyperbola:
    case GeomAbs_Parabola:
        return true;
    default:
        return false;
    }
}

bool needsAdaptiveIntegration(const TopoDS_Face& face) {
    if (!isElementarySurface(BRepAdaptor_Surface(face, false).GetType())) {
        return true;
    }
    for (TopExp_Explorer ex(face, TopAbs_EDGE); ex.More(); ex.Next()) {
        const TopoDS_Edge& edge = TopoDS::Edge(ex.Current());
        if (!isConic2d(BRepAdaptor_Curve2d(edge, face).GetType())) {
            return true;
        }
    }
    return false;
}

// OCCT gives each part of a Bezier curve the knots 0 and 1. So the spline form of a face that is
// swept along such a part has other parameters than the edges of the face. A spline keeps its
// parameters when it is cut.
TopoDS_Face withSplineBasis(const TopoDS_Face& face) {
    const auto sweptSurface = [](const TopoDS_Face& on) {
        TopLoc_Location location;
        Handle(Geom_Surface) surface = BRep_Tool::Surface(on, location);
        while (const auto trimmed = occ::down_cast<Geom_RectangularTrimmedSurface>(surface)) {
            surface = trimmed->BasisSurface();
        }
        return occ::down_cast<Geom_SweptSurface>(surface);
    };
    const Handle(Geom_SweptSurface) swept = sweptSurface(face);
    Handle(Geom_Curve) basis = swept.IsNull() ? Handle(Geom_Curve)() : swept->BasisCurve();
    while (const auto trimmed = occ::down_cast<Geom_TrimmedCurve>(basis)) {
        basis = trimmed->BasisCurve();
    }
    if (basis.IsNull() || !basis->IsKind(STANDARD_TYPE(Geom_BezierCurve))) {
        return face;
    }
    const Handle(Geom_BSplineCurve) spline = GeomConvert::CurveToBSplineCurve(basis);
    const TopoDS_Face copy = TopoDS::Face(BRepBuilderAPI_Copy(face).Shape());
    const Handle(Geom_SweptSurface) copied = sweptSurface(copy);
    if (const auto extrusion = occ::down_cast<Geom_SurfaceOfLinearExtrusion>(copied)) {
        extrusion->SetBasisCurve(spline);
    } else if (const auto revolution = occ::down_cast<Geom_SurfaceOfRevolution>(copied)) {
        revolution->SetBasisCurve(spline);
    }
    return copy;
}

// The adaptive pass refines only along a boundary curve. Across the surface it
// takes one fixed-order rule for each knot span, and it reads spans from BSpline
// surfaces alone. A swept or an offset surface is one span to it, however many
// spans the basis curve has, and the error it reports stays near zero: a prism
// on a 60-span spline came out 10% off (#481). Such a face is integrated on its
// BSpline form, which is exact for a sweep and approximate for an offset.
TopoDS_Face withKnotSpans(const TopoDS_Face& face) {
    const GeomAbs_SurfaceType type = BRepAdaptor_Surface(face, false).GetType();
    if (isElementarySurface(type) || type == GeomAbs_BSplineSurface ||
        type == GeomAbs_BezierSurface) {
        return face;
    }
    try {
        BRepBuilderAPI_NurbsConvert converter(withSplineBasis(face), false);
        if (converter.IsDone() && converter.Shape().ShapeType() == TopAbs_FACE) {
            return TopoDS::Face(converter.Shape());
        }
    } catch (const Standard_Failure&) {
    }
    return face;
}

bool hasSurface(const TopoDS_Face& face) {
    TopLoc_Location location;
    return !BRep_Tool::Surface(face, location).IsNull();
}

bool hasFreeformFace(const TopoDS_Shape& shape) {
    for (TopExp_Explorer ex(shape, TopAbs_FACE); ex.More(); ex.Next()) {
        const TopoDS_Face& face = TopoDS::Face(ex.Current());
        if (hasSurface(face) && needsAdaptiveIntegration(face)) {
            return true;
        }
    }
    return false;
}

gp_Pnt vertexCentroid(const TopoDS_Shape& shape) {
    gp_XYZ sum(0, 0, 0);
    int count = 0;
    for (TopExp_Explorer ex(shape, TopAbs_VERTEX); ex.More(); ex.Next(), ++count) {
        sum += BRep_Tool::Pnt(TopoDS::Vertex(ex.Current())).XYZ();
    }
    return gp_Pnt(count > 0 ? sum / count : sum);
}

// Relative error target for the adaptive pass. Measured on BSpline solids
// (a GTransform-scaled cylinder and sphere, a cut through one), it lands
// within ~2e-7 of the exact volume.
constexpr double kAdaptiveEps = 1e-8;

// BRepGProp's own face loop, choosing per face between its fixed-order Gauss
// quadrature (exact and fast on elementary faces) and its adaptive one, which
// gets a face with knot spans to work on.
// `Integrator` is BRepGProp_Vinert (volume) or BRepGProp_Sinert (area);
// `orientedOnly` skips INTERNAL/EXTERNAL faces, as the volume loop does.
template <typename Integrator>
void integrateFaces(const TopoDS_Shape& shape, GProp_GProps& props,
                    BRepGProp_MeshProps::BRepGProp_MeshObjType meshType, bool orientedOnly) {
    gp_Pnt systemOrigin(0, 0, 0);
    systemOrigin.Transform(shape.Location());
    props = GProp_GProps(systemOrigin);

    const gp_Pnt origin = vertexCentroid(shape);
    Integrator integrator;
    integrator.SetLocation(origin);
    BRepGProp_MeshProps meshProps(meshType);
    meshProps.SetLocation(origin);
    BRepGProp_Face faceIntegrand;
    BRepGProp_Domain domain;

    for (TopExp_Explorer ex(shape, TopAbs_FACE); ex.More(); ex.Next()) {
        const TopoDS_Face& original = TopoDS::Face(ex.Current());
        const TopAbs_Orientation orientation = original.Orientation();
        if (orientedOnly && orientation != TopAbs_FORWARD && orientation != TopAbs_REVERSED) {
            continue;
        }
        if (!hasSurface(original)) {
            TopLoc_Location location;
            const Handle(Poly_Triangulation)& mesh = BRep_Tool::Triangulation(original, location);
            if (!mesh.IsNull() && mesh->NbTriangles() > 0) {
                meshProps.Perform(mesh, location, orientation);
                props.Add(meshProps);
            }
            continue;
        }
        const bool adaptive = needsAdaptiveIntegration(original);
        const TopoDS_Face face = adaptive ? withKnotSpans(original) : original;
        faceIntegrand.Load(face);
        const bool naturalBounds = face.NbChildren() == 0;
        if (!naturalBounds) {
            domain.Init(face);
        }
        if (adaptive) {
            if (naturalBounds) {
                integrator.Perform(faceIntegrand, kAdaptiveEps);
            } else {
                integrator.Perform(faceIntegrand, domain, kAdaptiveEps);
            }
        } else if (naturalBounds) {
            integrator.Perform(faceIntegrand);
        } else {
            integrator.Perform(faceIntegrand, domain);
        }
        props.Add(integrator);
    }
}

} // namespace

// OCCT looks only for points where the line to the curve is perpendicular to it. An end of the
// curve has no such line, and on a spline the search is too coarse to find each one. So the ends
// and a sample of each span are candidates too, and each low point of the sample is refined.
double nearestParameter(const Handle(Geom_Curve) & curve, double first, double last,
                        const gp_Pnt& point) {
    double nearest = first;
    double distance = std::numeric_limits<double>::infinity();
    const auto consider = [&](double parameter) {
        const double candidate = point.SquareDistance(curve->Value(parameter));
        if (candidate < distance) {
            nearest = parameter;
            distance = candidate;
        }
    };
    const GeomAPI_ProjectPointOnCurve projection(point, curve, first, last);
    if (projection.NbPoints() > 0) {
        consider(projection.LowerDistanceParameter());
    }
    if (Precision::IsInfinite(first) || Precision::IsInfinite(last)) {
        return nearest;
    }
    consider(first);
    consider(last);

    const GeomAdaptor_Curve adaptor(curve, first, last);
    const GeomAbs_CurveType type = adaptor.GetType();
    if (type != GeomAbs_BSplineCurve && type != GeomAbs_BezierCurve &&
        type != GeomAbs_OffsetCurve && type != GeomAbs_OtherCurve) {
        return nearest;
    }
    const bool polynomial = type == GeomAbs_BSplineCurve || type == GeomAbs_BezierCurve;
    const int perSpan = polynomial ? 2 * adaptor.Degree() + 2 : 32;
    const int spans = adaptor.NbIntervals(GeomAbs_CN);
    NCollection_Array1<double> bounds(1, spans + 1);
    adaptor.Intervals(bounds, GeomAbs_CN);
    std::vector<double> parameters;
    std::vector<double> distances;
    for (int span = 1; span <= spans; ++span) {
        const double width = bounds(span + 1) - bounds(span);
        for (int i = span == 1 ? 0 : 1; i <= perSpan; ++i) {
            parameters.push_back(bounds(span) + width * i / perSpan);
            distances.push_back(point.SquareDistance(curve->Value(parameters.back())));
        }
    }
    for (size_t i = 0; i < parameters.size(); ++i) {
        const bool falls = i == 0 || distances[i] <= distances[i - 1];
        const bool rises = i + 1 == parameters.size() || distances[i] <= distances[i + 1];
        if (!falls || !rises) {
            continue;
        }
        double low = parameters[i == 0 ? i : i - 1];
        double high = parameters[i + 1 == parameters.size() ? i : i + 1];
        for (int step = 0; step < 60; ++step) {
            const double middle = (low + high) / 2;
            gp_Pnt on;
            gp_Vec tangent;
            curve->D1(middle, on, tangent);
            (gp_Vec(point, on).Dot(tangent) > 0.0 ? high : low) = middle;
        }
        consider(parameters[i]);
        consider((low + high) / 2);
    }
    return nearest;
}

void volumeProperties(const TopoDS_Shape& shape, GProp_GProps& props) {
    if (!hasFreeformFace(shape)) {
        BRepGProp::VolumeProperties(shape, props);
        return;
    }
    integrateFaces<BRepGProp_Vinert>(shape, props, BRepGProp_MeshProps::Vinert, true);
}

void surfaceProperties(const TopoDS_Shape& shape, GProp_GProps& props) {
    if (!hasFreeformFace(shape)) {
        BRepGProp::SurfaceProperties(shape, props);
        return;
    }
    integrateFaces<BRepGProp_Sinert>(shape, props, BRepGProp_MeshProps::Sinert, false);
}

namespace {

// The copy BRepBuilderAPI_Copy makes, except that each surface and curve is copied
// once: faces that share a surface before the copy share its copy after it. The
// merge tells two faces on a surface that is neither a plane nor an elementary
// surface apart by the surface object alone, so a copy per face would keep the
// pieces of a face a boolean split from merging back.
class SharedGeometryCopy final : public BRepTools_CopyModification {
  public:
    explicit SharedGeometryCopy(bool copyGeometry)
        : BRepTools_CopyModification(copyGeometry, Standard_False), copyGeometry_(copyGeometry) {}

    bool NewSurface(const TopoDS_Face& face, Handle(Geom_Surface) & surface,
                    TopLoc_Location& location, double& tolerance, bool& reverseWires,
                    bool& reverseFace) override {
        surface = BRep_Tool::Surface(face, location);
        tolerance = BRep_Tool::Tolerance(face);
        reverseWires = reverseFace = false;
        if (copyGeometry_ && !surface.IsNull())
            surface = once(surfaces_, surface);
        return true;
    }

    bool NewCurve(const TopoDS_Edge& edge, Handle(Geom_Curve) & curve, TopLoc_Location& location,
                  double& tolerance) override {
        double first = 0, last = 0;
        curve = BRep_Tool::Curve(edge, location, first, last);
        tolerance = BRep_Tool::Tolerance(edge);
        if (copyGeometry_ && !curve.IsNull())
            curve = once(curves_, curve);
        return true;
    }

  private:
    template <class T>
    static Handle(T)
        once(std::unordered_map<const T*, Handle(T)>& copies, const Handle(T) & original) {
        auto [it, added] = copies.try_emplace(original.get());
        if (added)
            it->second = occ::down_cast<T>(original->Copy());
        return it->second;
    }

    bool copyGeometry_;
    std::unordered_map<const Geom_Surface*, Handle(Geom_Surface)> surfaces_;
    std::unordered_map<const Geom_Curve*, Handle(Geom_Curve)> curves_;
};

class SharedCopy final : public BRepBuilderAPI_ModifyShape {
  public:
    SharedCopy(const TopoDS_Shape& shape, bool copyGeometry)
        : BRepBuilderAPI_ModifyShape(new SharedGeometryCopy(copyGeometry)) {
        DoModif(shape);
    }
};

} // namespace

namespace {

// Replaces an edge's curve by a line when the curve is one in all but type: a
// Bezier or BSpline of degree 1 with two poles, as a ruled loft gives each
// straight edge it makes. OCCT picks its exact line solutions by curve type, so
// such an edge sends every intersection down the general numeric path.
class StraightEdgeModification final : public BRepTools_Modification {
  public:
    bool NewSurface(const TopoDS_Face&, Handle(Geom_Surface) &, TopLoc_Location&, double&, bool&,
                    bool&) override {
        return false;
    }

    bool NewCurve(const TopoDS_Edge& edge, Handle(Geom_Curve) & curve, TopLoc_Location& location,
                  double& tolerance) override {
        Span span;
        if (!spanOf(edge, span))
            return false;
        double first = 0, last = 0;
        BRep_Tool::Curve(edge, location, first, last);
        curve = new Geom_Line(span.origin, span.direction);
        tolerance = BRep_Tool::Tolerance(edge);
        return true;
    }

    bool NewPoint(const TopoDS_Vertex&, gp_Pnt&, double&) override {
        return false;
    }

    bool NewCurve2d(const TopoDS_Edge& edge, const TopoDS_Face& face, const TopoDS_Edge&,
                    const TopoDS_Face&, Handle(Geom2d_Curve) & curve, double& tolerance) override {
        Span span;
        if (!spanOf(edge, span))
            return false;
        double first = 0, last = 0;
        Handle(Geom2d_Curve) old = BRep_Tool::CurveOnSurface(edge, face, first, last);
        if (old.IsNull())
            return false;
        tolerance = BRep_Tool::Tolerance(edge);
        const double newFirst = span.map(first);
        const double newLast = span.map(last);
        const gp_Pnt2d start = old->Value(first);
        const gp_Pnt2d end = old->Value(last);
        const double reach = start.Distance(end);
        if (isLinear(old) && reach > gp::Resolution()) {
            const gp_Dir2d direction(gp_Vec2d(start, end));
            if (std::abs(reach - (newLast - newFirst)) <= Precision::PConfusion()) {
                const gp_Pnt2d origin = start.Translated(gp_Vec2d(direction) * -newFirst);
                curve = new Geom2d_Line(origin, direction);
                return true;
            }
            NCollection_Array1<gp_Pnt2d> poles(1, 2);
            poles(1) = start;
            poles(2) = end;
            NCollection_Array1<double> knots(1, 2);
            knots(1) = newFirst;
            knots(2) = newLast;
            NCollection_Array1<int> multiplicities(1, 2);
            multiplicities.Init(2);
            curve = new Geom2d_BSplineCurve(poles, knots, multiplicities, 1);
            return true;
        }
        Handle(Geom2d_BSplineCurve) spline = Geom2dConvert::CurveToBSplineCurve(
            new Geom2d_TrimmedCurve(old, first, last), Convert_QuasiAngular);
        NCollection_Array1<double> knots(spline->Knots());
        for (int i = knots.Lower(); i <= knots.Upper(); ++i)
            knots(i) = span.map(knots(i));
        spline->SetKnots(knots);
        curve = spline;
        return true;
    }

    bool NewParameter(const TopoDS_Vertex& vertex, const TopoDS_Edge& edge, double& parameter,
                      double& tolerance) override {
        Span span;
        if (!spanOf(edge, span))
            return false;
        parameter = span.map(BRep_Tool::Parameter(vertex, edge));
        tolerance = BRep_Tool::Tolerance(vertex);
        return true;
    }

    GeomAbs_Shape Continuity(const TopoDS_Edge& edge, const TopoDS_Face& face1,
                             const TopoDS_Face& face2, const TopoDS_Edge&, const TopoDS_Face&,
                             const TopoDS_Face&) override {
        return BRep_Tool::Continuity(edge, face1, face2);
    }

    static bool applies(const TopoDS_Edge& edge) {
        Span span;
        return spanOf(edge, span);
    }

  private:
    // The line of an edge's curve, in the curve's own frame, and the map from the
    // curve's parameter to the line's, which is a length.
    struct Span {
        gp_Pnt origin;
        gp_Dir direction;
        double start = 0;
        double scale = 1;
        double map(double parameter) const {
            return (parameter - start) * scale;
        }
    };

    static bool spanOf(const TopoDS_Edge& edge, Span& span) {
        if (BRep_Tool::Degenerated(edge))
            return false;
        TopLoc_Location location;
        double first = 0, last = 0;
        Handle(Geom_Curve) curve = BRep_Tool::Curve(edge, location, first, last);
        while (!curve.IsNull() && curve->IsKind(STANDARD_TYPE(Geom_TrimmedCurve)))
            curve = occ::down_cast<Geom_TrimmedCurve>(curve)->BasisCurve();
        if (curve.IsNull())
            return false;
        gp_Pnt from, to;
        if (Handle(Geom_BezierCurve) bezier = occ::down_cast<Geom_BezierCurve>(curve)) {
            if (bezier->NbPoles() != 2 || bezier->IsRational())
                return false;
            from = bezier->Pole(1);
            to = bezier->Pole(2);
        } else if (Handle(Geom_BSplineCurve) spline = occ::down_cast<Geom_BSplineCurve>(curve)) {
            if (spline->NbPoles() != 2 || spline->Degree() != 1 || spline->IsRational())
                return false;
            from = spline->Pole(1);
            to = spline->Pole(2);
        } else {
            return false;
        }
        const double length = from.Distance(to);
        const double width = curve->LastParameter() - curve->FirstParameter();
        if (length <= Precision::Confusion() || width <= Precision::PConfusion())
            return false;
        span.origin = from;
        span.direction = gp_Dir(gp_Vec(from, to));
        span.start = curve->FirstParameter();
        span.scale = length / width;
        return true;
    }

    static bool isLinear(Handle(Geom2d_Curve) curve) {
        while (curve->IsKind(STANDARD_TYPE(Geom2d_TrimmedCurve)))
            curve = occ::down_cast<Geom2d_TrimmedCurve>(curve)->BasisCurve();
        if (curve->IsKind(STANDARD_TYPE(Geom2d_Line)))
            return true;
        if (Handle(Geom2d_BezierCurve) bezier = occ::down_cast<Geom2d_BezierCurve>(curve))
            return bezier->NbPoles() == 2 && !bezier->IsRational();
        if (Handle(Geom2d_BSplineCurve) spline = occ::down_cast<Geom2d_BSplineCurve>(curve))
            return spline->NbPoles() == 2 && spline->Degree() == 1 && !spline->IsRational();
        return false;
    }
};

} // namespace

static bool hasStraightSplineEdge(const TopoDS_Shape& shape) {
    for (TopExp_Explorer ex(shape, TopAbs_EDGE); ex.More(); ex.Next()) {
        if (StraightEdgeModification::applies(TopoDS::Edge(ex.Current())))
            return true;
    }
    return false;
}

TopoDS_Shape straightenEdges(const TopoDS_Shape& shape) {
    if (!hasStraightSplineEdge(shape))
        return shape;
    BRepTools_Modifier modifier(shape, new StraightEdgeModification());
    return modifier.IsDone() ? modifier.ModifiedShape(shape) : shape;
}

StraightenedLoft::StraightenedLoft(BRepOffsetAPI_ThruSections& loft) : loft_(loft) {
    const TopoDS_Shape& lofted = loft.Shape();
    myShape = lofted;
    if (hasStraightSplineEdge(lofted)) {
        modifier_ = std::make_unique<BRepTools_Modifier>(lofted, new StraightEdgeModification());
        if (modifier_->IsDone()) {
            TopExp::MapShapes(lofted, lofted_);
            myShape = modifier_->ModifiedShape(lofted);
        } else {
            modifier_.reset();
        }
    }
    first_ = image(loft.FirstShape());
    last_ = image(loft.LastShape());
    Done();
}

TopoDS_Shape StraightenedLoft::image(const TopoDS_Shape& shape) const {
    if (!modifier_ || shape.IsNull() || !lofted_.Contains(shape))
        return shape;
    return modifier_->ModifiedShape(shape);
}

const NCollection_List<TopoDS_Shape>&
StraightenedLoft::images(const NCollection_List<TopoDS_Shape>& shapes) {
    myGenerated.Clear();
    for (const TopoDS_Shape& shape : shapes)
        myGenerated.Append(image(shape));
    return myGenerated;
}

const NCollection_List<TopoDS_Shape>& StraightenedLoft::Generated(const TopoDS_Shape& shape) {
    return images(loft_.Generated(shape));
}

const NCollection_List<TopoDS_Shape>& StraightenedLoft::Modified(const TopoDS_Shape& shape) {
    return images(loft_.Modified(shape));
}

bool StraightenedLoft::IsDeleted(const TopoDS_Shape& shape) {
    return loft_.IsDeleted(shape);
}

TopoDS_Shape unifyCopy(const TopoDS_Shape& shape, const UnifyOptions& options,
                       Handle(BRepTools_History) * history) {
    // The merge only reads geometry, except that joining BSplines can make one of
    // their surfaces periodic in place, so only then is the geometry copied too.
    SharedCopy copy(shape, options.concatBSplines);
    ShapeUpgrade_UnifySameDomain unifier(copy.Shape(), Standard_True, Standard_True,
                                         options.concatBSplines);
    if (options.linearTolerance > 0.0)
        unifier.SetLinearTolerance(options.linearTolerance);
    if (options.angularTolerance > 0.0)
        unifier.SetAngularTolerance(options.angularTolerance);
    unifier.Build();
    // Nothing merged: hand back the input, so its faces keep their identity.
    if (unifier.Shape().IsSame(copy.Shape())) {
        if (history != nullptr)
            *history = new BRepTools_History();
        return shape;
    }
    if (history != nullptr) {
        NCollection_List<TopoDS_Shape> arguments;
        arguments.Append(shape);
        Handle(BRepTools_History) composed = new BRepTools_History(arguments, copy);
        composed->Merge(unifier.History());
        *history = composed;
    }
    return unifier.Shape();
}

namespace {

constexpr int kSamplesPerEdge = 4;

/// A closed section's edges in order round the wire, with points along each in that direction.
struct SectionLoop {
    std::vector<TopoDS_Edge> edges;
    std::vector<gp_XYZ> samples;
    gp_XYZ centre;
};

SectionLoop sectionLoop(const TopoDS_Wire& wire) {
    SectionLoop loop;
    for (BRepTools_WireExplorer it(wire); it.More(); it.Next()) {
        const TopoDS_Edge& edge = it.Current();
        loop.edges.push_back(edge);
        const BRepAdaptor_Curve curve(edge);
        const double first = curve.FirstParameter(), last = curve.LastParameter();
        const bool forward = edge.Orientation() != TopAbs_REVERSED;
        for (int k = 0; k < kSamplesPerEdge; k++) {
            const double t = (k + 0.5) / kSamplesPerEdge;
            loop.samples.push_back(
                curve.Value(forward ? first + t * (last - first) : last - t * (last - first))
                    .XYZ());
        }
    }
    loop.centre = gp_XYZ(0, 0, 0);
    for (const gp_XYZ& p : loop.samples)
        loop.centre += p / static_cast<double>(loop.samples.size());
    return loop;
}

/// `loop`'s samples relative to its centre, read from edge `offset`, backwards if `reversed`.
std::vector<gp_XYZ> samplesFrom(const SectionLoop& loop, int offset, bool reversed) {
    const int count = static_cast<int>(loop.edges.size());
    std::vector<gp_XYZ> out;
    out.reserve(loop.samples.size());
    for (int j = 0; j < count; j++) {
        const int edge =
            reversed ? ((offset - 1 - j) % count + count) % count : (offset + j) % count;
        for (int k = 0; k < kSamplesPerEdge; k++) {
            out.push_back(
                loop.samples[edge * kSamplesPerEdge + (reversed ? kSamplesPerEdge - 1 - k : k)] -
                loop.centre);
        }
    }
    return out;
}

TopoDS_Wire wireFrom(const SectionLoop& loop, int offset, bool reversed) {
    const int count = static_cast<int>(loop.edges.size());
    BRepBuilderAPI_MakeWire wire;
    for (int j = 0; j < count; j++) {
        if (reversed) {
            wire.Add(
                TopoDS::Edge(loop.edges[((offset - 1 - j) % count + count) % count].Reversed()));
        } else {
            wire.Add(loop.edges[(offset + j) % count]);
        }
    }
    return wire.Wire();
}

// ThruSections picks where each closed section starts, and with sections a
// quarter turn or more apart it can pick badly and twist the loft into a smaller
// valid solid. Here each section starts where the one before it does, carried
// along the loop: its points are turned from one section's direction of travel
// to the next, and the start and direction that land closest are taken. Empty
// when the sections do not all have the same number of edges.
std::vector<TopoDS_Shape> alignLoopSections(const std::vector<TopoDS_Shape>& sections) {
    std::vector<SectionLoop> loops;
    for (const TopoDS_Shape& s : sections) {
        if (s.IsNull() || s.ShapeType() != TopAbs_WIRE || !BRep_Tool::IsClosed(s))
            return {};
        loops.push_back(sectionLoop(TopoDS::Wire(s)));
        if (loops.back().edges.empty() || loops.back().edges.size() != loops.front().edges.size()) {
            return {};
        }
    }
    const int count = static_cast<int>(loops.size()),
              edges = static_cast<int>(loops.front().edges.size());
    std::vector<gp_XYZ> travel;
    for (int i = 0; i < count; i++)
        travel.push_back(loops[(i + 1) % count].centre - loops[(i + count - 1) % count].centre);

    std::vector<TopoDS_Shape> aligned{wireFrom(loops[0], 0, false)};
    std::vector<gp_XYZ> carried = samplesFrom(loops[0], 0, false);
    for (int i = 1; i < count; i++) {
        if (travel[i - 1].Modulus() > 1.0e-9 && travel[i].Modulus() > 1.0e-9) {
            const gp_Dir from(travel[i - 1]), to(travel[i]);
            const double angle = from.Angle(to);
            if (angle > 1.0e-9 && angle < M_PI - 1.0e-9) {
                gp_Trsf turn;
                turn.SetRotation(gp_Ax1(gp_Pnt(0, 0, 0), from.Crossed(to)), angle);
                for (gp_XYZ& p : carried)
                    turn.Transforms(p);
            }
        }
        double closest = std::numeric_limits<double>::max();
        int offset = 0;
        bool reversed = false;
        for (int backwards = 0; backwards < 2; backwards++) {
            for (int o = 0; o < edges; o++) {
                const std::vector<gp_XYZ> candidate = samplesFrom(loops[i], o, backwards == 1);
                double distance = 0;
                for (size_t q = 0; q < candidate.size(); q++)
                    distance += (candidate[q] - carried[q]).SquareModulus();
                if (distance < closest - 1.0e-9) {
                    closest = distance;
                    offset = o;
                    reversed = backwards == 1;
                }
            }
        }
        aligned.push_back(wireFrom(loops[i], offset, reversed));
        carried = samplesFrom(loops[i], offset, reversed);
    }
    return aligned;
}

} // namespace

void addLoftSections(BRepOffsetAPI_ThruSections& maker, const std::vector<TopoDS_Shape>& wires) {
    std::vector<TopoDS_Shape> loop;
    if (wires.size() >= 4 && wires.front().IsEqual(wires.back())) {
        loop = alignLoopSections({wires.begin(), wires.end() - 1});
    }
    if (loop.empty()) {
        for (const TopoDS_Shape& wire : wires)
            maker.AddWire(TopoDS::Wire(wire));
        return;
    }
    // The sections are already matched, start for start.
    maker.CheckCompatibility(Standard_False);
    for (const TopoDS_Shape& wire : loop)
        maker.AddWire(TopoDS::Wire(wire));
    maker.AddWire(TopoDS::Wire(loop.front()));
}

namespace {

// A rational Bezier patch in homogeneous form: pole (i, j) is stored at
// 4 * (i * nv + j) as (w*x, w*y, w*z, w). [u0, u1] x [v0, v1] is the part of
// the face's surface parameter space it covers.
struct HullPatch {
    int nu = 0;
    int nv = 0;
    std::vector<double> poles;
    double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
    int depth = 0;

    double* pole(int i, int j) {
        return &poles[4 * static_cast<size_t>(i * nv + j)];
    }
    const double* pole(int i, int j) const {
        return &poles[4 * static_cast<size_t>(i * nv + j)];
    }
    double coord(int i, int j, int axis) const {
        const double* p = pole(i, j);
        return p[axis] / p[3];
    }
};

HullPatch hullPatch(const Geom_BezierSurface& surface, double u0, double u1, double v0, double v1) {
    HullPatch patch;
    patch.nu = surface.NbUPoles();
    patch.nv = surface.NbVPoles();
    patch.poles.resize(4 * static_cast<size_t>(patch.nu * patch.nv));
    patch.u0 = u0;
    patch.u1 = u1;
    patch.v0 = v0;
    patch.v1 = v1;
    for (int i = 0; i < patch.nu; ++i) {
        for (int j = 0; j < patch.nv; ++j) {
            const gp_Pnt p = surface.Pole(i + 1, j + 1);
            const double w = surface.Weight(i + 1, j + 1);
            double* h = patch.pole(i, j);
            h[0] = p.X() * w;
            h[1] = p.Y() * w;
            h[2] = p.Z() * w;
            h[3] = w;
        }
    }
    return patch;
}

// De Casteljau split at the parameter midpoint, along u or along v.
void splitPatch(const HullPatch& patch, bool alongU, HullPatch& low, HullPatch& high) {
    low = patch;
    high = patch;
    low.depth = high.depth = patch.depth + 1;
    const int n = alongU ? patch.nu : patch.nv;
    const int rows = alongU ? patch.nv : patch.nu;
    std::vector<double> work(4 * static_cast<size_t>(n));
    for (int r = 0; r < rows; ++r) {
        auto at = [&](HullPatch& p, int k) { return alongU ? p.pole(k, r) : p.pole(r, k); };
        for (int k = 0; k < n; ++k) {
            const double* src = alongU ? patch.pole(k, r) : patch.pole(r, k);
            std::copy(src, src + 4, &work[4 * static_cast<size_t>(k)]);
        }
        std::copy(&work[0], &work[4], at(low, 0));
        std::copy(&work[4 * static_cast<size_t>(n - 1)], &work[4 * static_cast<size_t>(n)],
                  at(high, n - 1));
        for (int level = 1; level < n; ++level) {
            for (int k = 0; k < n - level; ++k) {
                for (int c = 0; c < 4; ++c) {
                    work[4 * k + c] = 0.5 * (work[4 * k + c] + work[4 * (k + 1) + c]);
                }
            }
            std::copy(&work[0], &work[4], at(low, level));
            const int last = n - 1 - level;
            std::copy(&work[4 * static_cast<size_t>(last)],
                      &work[4 * static_cast<size_t>(last + 1)], at(high, last));
        }
    }
    if (alongU) {
        const double mid = 0.5 * (patch.u0 + patch.u1);
        low.u1 = mid;
        high.u0 = mid;
    } else {
        const double mid = 0.5 * (patch.v0 + patch.v1);
        low.v1 = mid;
        high.v0 = mid;
    }
}

// Extremes 0..2 are the x/y/z minima, 3..5 the maxima, each with the surface
// parameters of the point that attains it.
struct SurfaceExtremes {
    double value[6];
    double u[6];
    double v[6];
    bool converged[6];
};

void takeCorners(const HullPatch& patch, SurfaceExtremes& ext) {
    const int is[2] = {0, patch.nu - 1};
    const int js[2] = {0, patch.nv - 1};
    for (int a = 0; a < 2; ++a) {
        for (int b = 0; b < 2; ++b) {
            for (int axis = 0; axis < 3; ++axis) {
                const double c = patch.coord(is[a], js[b], axis);
                const double u = a == 0 ? patch.u0 : patch.u1;
                const double v = b == 0 ? patch.v0 : patch.v1;
                if (c < ext.value[axis]) {
                    ext.value[axis] = c;
                    ext.u[axis] = u;
                    ext.v[axis] = v;
                }
                if (c > ext.value[axis + 3]) {
                    ext.value[axis + 3] = c;
                    ext.u[axis + 3] = u;
                    ext.v[axis + 3] = v;
                }
            }
        }
    }
}

// How far the control net bends along u (or v) in the coordinates still being
// searched: the larger second difference picks the direction worth splitting.
double bend(const HullPatch& patch, bool alongU, const bool open[6]) {
    const int n = alongU ? patch.nu : patch.nv;
    const int rows = alongU ? patch.nv : patch.nu;
    double worst = 0;
    for (int axis = 0; axis < 3; ++axis) {
        if (!open[axis] && !open[axis + 3]) {
            continue;
        }
        for (int r = 0; r < rows; ++r) {
            for (int k = 1; k + 1 < n; ++k) {
                auto c = [&](int i) {
                    return alongU ? patch.coord(i, r, axis) : patch.coord(r, i, axis);
                };
                worst = std::max(worst, std::abs(c(k - 1) - 2 * c(k) + c(k + 1)));
            }
        }
    }
    return worst;
}

// Splits per face before an unfinished direction falls back to OCCT's bounds.
constexpr int kHullSplitBudget = 20000;
constexpr int kHullMaxDepth = 64;

// The extremes of a BSpline or Bezier face's surface over the face's UV box,
// each certified by the convex hull of the control net: a patch whose hull
// cannot beat the best point found so far is dropped, and the rest are split.
// Returns false for any other surface.
bool surfaceExtremes(const TopoDS_Face& face, SurfaceExtremes& ext) {
    BRepAdaptor_Surface surface(face, false);
    if (surface.GetType() != GeomAbs_BSplineSurface && surface.GetType() != GeomAbs_BezierSurface) {
        return false;
    }
    double u0 = 0, u1 = 0, v0 = 0, v1 = 0;
    BRepTools::UVBounds(face, u0, u1, v0, v1);

    // A periodic direction is searched over one whole period, a superset of
    // the face's range there; its witnesses are mapped back into the face's
    // range before they are classified.
    double uPeriod = 0;
    double vPeriod = 0;
    std::vector<HullPatch> stack;
    try {
        if (surface.GetType() == GeomAbs_BSplineSurface) {
            Handle(Geom_BSplineSurface) bspline =
                Handle(Geom_BSplineSurface)::DownCast(surface.BSpline()->Copy());
            // GeomConvert_BSplineSurfaceToBezierSurface keeps only the first span
            // of a periodic surface asked for its whole period.
            if (bspline->IsUPeriodic()) {
                uPeriod = bspline->UPeriod();
                bspline->SetUNotPeriodic();
            }
            if (bspline->IsVPeriodic()) {
                vPeriod = bspline->VPeriod();
                bspline->SetVNotPeriodic();
            }
            double su0 = 0, su1 = 0, sv0 = 0, sv1 = 0;
            bspline->Bounds(su0, su1, sv0, sv1);
            const double cu0 = uPeriod > 0 ? su0 : std::max(u0, su0);
            const double cu1 = uPeriod > 0 ? su1 : std::min(u1, su1);
            const double cv0 = vPeriod > 0 ? sv0 : std::max(v0, sv0);
            const double cv1 = vPeriod > 0 ? sv1 : std::min(v1, sv1);
            if (!(cu1 - cu0 > Precision::PConfusion()) || !(cv1 - cv0 > Precision::PConfusion())) {
                return false;
            }
            GeomConvert_BSplineSurfaceToBezierSurface converter(bspline, cu0, cu1, cv0, cv1,
                                                                Precision::PConfusion());
            const int nu = converter.NbUPatches();
            const int nv = converter.NbVPatches();
            NCollection_Array2<Handle(Geom_BezierSurface)> patches(1, nu, 1, nv);
            converter.Patches(patches);
            NCollection_Array1<double> uKnots(1, nu + 1);
            NCollection_Array1<double> vKnots(1, nv + 1);
            converter.UKnots(uKnots);
            converter.VKnots(vKnots);
            for (int i = 1; i <= nu; ++i) {
                for (int j = 1; j <= nv; ++j) {
                    stack.push_back(hullPatch(*patches(i, j), uKnots(i), uKnots(i + 1), vKnots(j),
                                              vKnots(j + 1)));
                }
            }
        } else if (surface.GetType() == GeomAbs_BezierSurface) {
            const double cu0 = std::max(u0, 0.0);
            const double cu1 = std::min(u1, 1.0);
            const double cv0 = std::max(v0, 0.0);
            const double cv1 = std::min(v1, 1.0);
            if (!(cu1 - cu0 > Precision::PConfusion()) || !(cv1 - cv0 > Precision::PConfusion())) {
                return false;
            }
            Handle(Geom_BezierSurface) bezier =
                Handle(Geom_BezierSurface)::DownCast(surface.Bezier()->Copy());
            bezier->Segment(cu0, cu1, cv0, cv1);
            stack.push_back(hullPatch(*bezier, cu0, cu1, cv0, cv1));
        } else {
            return false;
        }
    } catch (const Standard_Failure&) {
        return false;
    }

    for (int d = 0; d < 6; ++d) {
        ext.value[d] = d < 3 ? RealLast() : -RealLast();
        ext.u[d] = u0;
        ext.v[d] = v0;
        ext.converged[d] = true;
    }
    Bnd_Box hull;
    for (const HullPatch& patch : stack) {
        takeCorners(patch, ext);
        for (int i = 0; i < patch.nu; ++i) {
            for (int j = 0; j < patch.nv; ++j) {
                hull.Add(gp_Pnt(patch.coord(i, j, 0), patch.coord(i, j, 1), patch.coord(i, j, 2)));
            }
        }
    }
    const double tol = std::max(Precision::Confusion(), 1e-10 * std::sqrt(hull.SquareExtent()));

    int splits = 0;
    while (!stack.empty()) {
        HullPatch patch = std::move(stack.back());
        stack.pop_back();
        bool open[6];
        bool anyOpen = false;
        for (int axis = 0; axis < 3; ++axis) {
            double lo = RealLast();
            double hi = -RealLast();
            for (int i = 0; i < patch.nu; ++i) {
                for (int j = 0; j < patch.nv; ++j) {
                    const double c = patch.coord(i, j, axis);
                    lo = std::min(lo, c);
                    hi = std::max(hi, c);
                }
            }
            open[axis] = lo < ext.value[axis] - tol;
            open[axis + 3] = hi > ext.value[axis + 3] + tol;
            anyOpen = anyOpen || open[axis] || open[axis + 3];
        }
        if (!anyOpen) {
            continue;
        }
        if (patch.depth >= kHullMaxDepth || splits >= kHullSplitBudget) {
            for (int d = 0; d < 6; ++d) {
                ext.converged[d] = ext.converged[d] && !open[d];
            }
            continue;
        }
        const bool alongU =
            patch.nv < 3 || (patch.nu >= 3 && bend(patch, true, open) >= bend(patch, false, open));
        HullPatch low, high;
        splitPatch(patch, alongU, low, high);
        ++splits;
        takeCorners(low, ext);
        takeCorners(high, ext);
        stack.push_back(std::move(low));
        stack.push_back(std::move(high));
    }
    for (int d = 0; d < 6; ++d) {
        if (uPeriod > 0) {
            ext.u[d] = ElCLib::InPeriod(ext.u[d], u0, u0 + uPeriod);
        }
        if (vPeriod > 0) {
            ext.v[d] = ElCLib::InPeriod(ext.v[d], v0, v0 + vPeriod);
        }
    }
    return true;
}

void addFaceBounds(const TopoDS_Face& face, Bnd_Box& box, bool useTriangulation) {
    TopLoc_Location location;
    const Handle(Poly_Triangulation)& mesh = BRep_Tool::Triangulation(face, location);
    SurfaceExtremes ext;
    if ((useTriangulation && !mesh.IsNull()) || !hasSurface(face) || !surfaceExtremes(face, ext)) {
        BRepBndLib::AddOptimal(face, box, useTriangulation, false);
        return;
    }

    // An extreme of the surface over the UV box is the face's own only when the
    // point attaining it lies on the face; otherwise the face's extreme is on
    // its boundary (or elsewhere inside), which OCCT's face bounds cover.
    const double tol2d =
        std::max(BRepAdaptor_Surface(face, false).UResolution(BRep_Tool::Tolerance(face)),
                 Precision::PConfusion());
    BRepTopAdaptor_FClass2d classifier(face, tol2d);
    bool certified[6];
    bool allCertified = true;
    for (int d = 0; d < 6; ++d) {
        const bool onFace = classifier.Perform(gp_Pnt2d(ext.u[d], ext.v[d])) != TopAbs_OUT;
        certified[d] = onFace && ext.converged[d];
        if (!onFace) {
            ext.value[d] = d < 3 ? RealLast() : -RealLast();
        }
        allCertified = allCertified && certified[d];
    }
    double lo[3] = {ext.value[0], ext.value[1], ext.value[2]};
    double hi[3] = {ext.value[3], ext.value[4], ext.value[5]};
    if (!allCertified) {
        Bnd_Box occt;
        BRepBndLib::AddOptimal(face, occt, useTriangulation, false);
        if (!occt.IsVoid()) {
            double o[6];
            occt.Get(o[0], o[1], o[2], o[3], o[4], o[5]);
            for (int axis = 0; axis < 3; ++axis) {
                lo[axis] = std::min(lo[axis], o[axis]);
                hi[axis] = std::max(hi[axis], o[axis + 3]);
            }
        }
    }
    if (lo[0] > hi[0] || lo[1] > hi[1] || lo[2] > hi[2]) {
        return;
    }
    Bnd_Box faceBox;
    faceBox.Update(lo[0], lo[1], lo[2], hi[0], hi[1], hi[2]);
    faceBox.Enlarge(Precision::Confusion());
    box.Add(faceBox);
}

} // namespace

void addPreciseBounds(const TopoDS_Shape& shape, Bnd_Box& box, bool useTriangulation) {
    for (TopExp_Explorer ex(shape, TopAbs_FACE); ex.More(); ex.Next()) {
        addFaceBounds(TopoDS::Face(ex.Current()), box, useTriangulation);
    }
    for (TopExp_Explorer ex(shape, TopAbs_EDGE, TopAbs_FACE); ex.More(); ex.Next()) {
        BRepBndLib::AddOptimal(ex.Current(), box, useTriangulation, false);
    }
    for (TopExp_Explorer ex(shape, TopAbs_VERTEX, TopAbs_EDGE); ex.More(); ex.Next()) {
        BRepBndLib::AddOptimal(ex.Current(), box, useTriangulation, false);
    }
}

// --- Curves near points ---

std::vector<gp_Pnt> distinctPoints(const std::vector<double>& flat) {
    std::vector<gp_Pnt> points;
    for (size_t i = 0; i + 2 < flat.size(); i += 3) {
        const gp_Pnt point(flat[i], flat[i + 1], flat[i + 2]);
        if (points.empty() || points.back().Distance(point) > Precision::Confusion()) {
            points.push_back(point);
        }
    }
    return points;
}

Handle(Geom_BSplineCurve) cubicThrough(const std::vector<gp_Pnt>& points) {
    const int count = static_cast<int>(points.size());
    Handle(NCollection_HArray1<gp_Pnt>) stops = new NCollection_HArray1<gp_Pnt>(1, count);
    for (int i = 0; i < count; ++i) {
        stops->SetValue(i + 1, points[i]);
    }
    GeomAPI_Interpolate interpolation(stops, false, Precision::Confusion());
    interpolation.Perform();
    return interpolation.IsDone() ? interpolation.Curve() : nullptr;
}

Handle(Geom_BSplineCurve) calmCubic(const std::vector<gp_Pnt>& points) {
    // Points on the line of a long gap, each step at most two times as long as the one next to it.
    constexpr double kGrowth = 2.0;
    const auto gap = [&points](size_t i) {
        return i + 1 < points.size() ? points[i].Distance(points[i + 1])
                                     : std::numeric_limits<double>::infinity();
    };
    std::vector<gp_Pnt> stops{points.front()};
    for (size_t i = 0; i + 1 < points.size(); ++i) {
        const double length = gap(i);
        if (!std::isfinite(length)) {
            return nullptr;
        }
        double low = 0.0, high = length;
        double lowStep = kGrowth * (i > 0 ? gap(i - 1) : gap(points.size()));
        double highStep = kGrowth * gap(i + 1);
        std::vector<double> before, after;
        while (high - low > 1.5 * std::min(lowStep, highStep)) {
            if (lowStep <= highStep) {
                before.push_back(low += lowStep);
                lowStep *= kGrowth;
            } else {
                after.push_back(high -= highStep);
                highStep *= kGrowth;
            }
        }
        before.insert(before.end(), after.rbegin(), after.rend());
        const gp_Vec line(points[i], points[i + 1]);
        for (const double at : before) {
            stops.push_back(points[i].Translated(line * (at / length)));
        }
        stops.push_back(points[i + 1]);
    }
    return cubicThrough(stops);
}

bool swings(const Handle(Geom_BSplineCurve) & curve, const Handle(Geom_BSplineCurve) & calm) {
    const auto length = [](const Handle(Geom_BSplineCurve) & of) {
        return GCPnts_AbscissaPoint::Length(GeomAdaptor_Curve(of));
    };
    return !calm.IsNull() && !(length(curve) <= 1.25 * length(calm));
}

// --- Fillets ---

namespace {

using ShapeNeighbours = NCollection_IndexedDataMap<TopoDS_Shape, NCollection_List<TopoDS_Shape>,
                                                   TopTools_ShapeMapHasher>;

// How far a fillet of `radius` goes from `edge` on its two faces.
double filletReach(const TopoDS_Edge& edge, const NCollection_List<TopoDS_Shape>& faces,
                   double radius) {
    const TopoDS_Face& one = TopoDS::Face(faces.First());
    const TopoDS_Face& other = TopoDS::Face(faces.Last());
    const BRepAdaptor_Curve curve(edge);
    const double first = curve.FirstParameter(), last = curve.LastParameter();
    double widest = 1.0;
    for (const double at : {0.1, 0.5, 0.9}) {
        gp_Dir normal, next;
        BOPTools_AlgoTools3D::GetNormalToFaceOnEdge(edge, one, first + at * (last - first), normal);
        BOPTools_AlgoTools3D::GetNormalToFaceOnEdge(edge, other, first + at * (last - first), next);
        const double angle = normal.Angle(next);
        const double turn = one.Orientation() == other.Orientation() ? angle : M_PI - angle;
        widest = std::max(widest, std::tan(std::min(turn, 0.95 * M_PI) / 2));
    }
    return radius * widest;
}

} // namespace

FilletBase mergeFlatEdges(const TopoDS_Shape& solid, const std::vector<TopoDS_Edge>& edges,
                          const std::vector<double>& starts, const std::vector<double>& ends,
                          FlatEdges which) {
    constexpr double kFlat = 1e-6;
    ShapeNeighbours facesOf;
    TopExp::MapShapesAndUniqueAncestors(solid, TopAbs_EDGE, TopAbs_FACE, facesOf);

    const auto isFlat = [&facesOf, which](const TopoDS_Shape& edge) {
        const NCollection_List<TopoDS_Shape>* faces = facesOf.Seek(edge);
        if (faces == nullptr || faces->Extent() != 2) {
            return false;
        }
        const BRepAdaptor_Surface first(TopoDS::Face(faces->First()), false);
        const BRepAdaptor_Surface last(TopoDS::Face(faces->Last()), false);
        if (which == FlatEdges::InReach && first.GetType() == GeomAbs_Cylinder &&
            last.GetType() == GeomAbs_Cylinder) {
            const gp_Cylinder one = first.Cylinder(), other = last.Cylinder();
            return one.Axis().IsCoaxial(other.Axis(), kFlat, Precision::Confusion()) &&
                   std::abs(one.Radius() - other.Radius()) < Precision::Confusion();
        }
        const auto normal = [](const TopoDS_Shape& face, gp_Dir& direction) {
            const BRepAdaptor_Surface surface(TopoDS::Face(face), false);
            if (surface.GetType() != GeomAbs_Plane) {
                return false;
            }
            const gp_Ax3 frame = surface.Plane().Position();
            direction = frame.Direct() == (face.Orientation() != TopAbs_REVERSED)
                            ? frame.Direction()
                            : frame.Direction().Reversed();
            return true;
        };
        gp_Dir one, other;
        return normal(faces->First(), one) && normal(faces->Last(), other) &&
               one.Angle(other) < kFlat;
    };

    FilletBase base{solid, nullptr, edges};
    ShapeSet inPlane;
    std::vector<Bnd_Box> boxes;
    for (int i = 1; i <= facesOf.Extent(); ++i) {
        if (isFlat(facesOf.FindKey(i))) {
            inPlane.Add(facesOf.FindKey(i));
            BRepBndLib::Add(facesOf.FindKey(i), boxes.emplace_back(), false);
        }
    }
    if (inPlane.IsEmpty()) {
        return base;
    }

    // The fillet goes on along each edge that continues a given one without a corner.
    BRepFilletAPI_MakeFillet chains(solid);
    for (TopoDS_Edge& edge : base.edges) {
        if (inPlane.Contains(edge)) {
            edge.Nullify();
        } else {
            chains.Add(edge);
        }
    }
    ShapeNeighbours edgesOf;
    TopExp::MapShapesAndUniqueAncestors(solid, TopAbs_VERTEX, TopAbs_EDGE, edgesOf);
    ShapeSet flat, beside, keptVertices;
    for (int chain = 1; chain <= chains.NbContours(); ++chain) {
        std::set<double> radii;
        for (size_t i = 0; i < base.edges.size(); ++i) {
            if (!base.edges[i].IsNull() && chains.Contour(base.edges[i]) == chain) {
                radii.insert({starts[i], ends[i]});
            }
        }
        for (int i = 1; i <= chains.NbEdges(chain); ++i) {
            const TopoDS_Edge& edge = chains.Edge(chain, i);
            const NCollection_List<TopoDS_Shape>& faces = facesOf.FindFromKey(edge);
            beside.Add(faces.First());
            beside.Add(faces.Last());
            for (const TopoDS_Vertex& vertex :
                 {TopExp::FirstVertex(edge), TopExp::LastVertex(edge)}) {
                if (radii.size() > 1) {
                    keptVertices.Add(vertex);
                }
                const NCollection_List<TopoDS_Shape>& around = edgesOf.FindFromKey(vertex);
                const auto isInPlane = [&](const TopoDS_Shape& at) { return inPlane.Contains(at); };
                const auto flatOnes = std::count_if(around.begin(), around.end(), isInPlane);
                // With fewer than three other edges, the fillet crosses the flat edge there.
                for (const TopoDS_Shape& ending : around) {
                    if (around.Extent() - flatOnes >= 3 && isInPlane(ending)) {
                        flat.Add(ending);
                    }
                }
            }
            // At a corner that points inward, two fillets meet farther away than each one reaches.
            const double reach = 1.5 * filletReach(edge, faces, *radii.rbegin());
            Bnd_Box region;
            BRepBndLib::Add(edge, region, false);
            region.Enlarge(reach);
            for (int j = 1; j <= inPlane.Extent(); ++j) {
                const TopoDS_Edge& near = TopoDS::Edge(inPlane(j));
                TopoDS_Vertex shared;
                if (!region.IsOut(boxes[j - 1]) && !flat.Contains(near) &&
                    !TopExp::CommonVertex(near, edge, shared) &&
                    BRepExtrema_DistShapeShape(near, edge).Value() < reach) {
                    flat.Add(near);
                }
            }
        }
    }

    for (const TopoDS_Shape& edge : flat) {
        beside.Add(facesOf.FindFromKey(edge).First());
    }
    // Faces that become one get one number. A flat edge that stays between them would keep them
    // apart.
    const ShapeSet& through = which == FlatEdges::Beside ? inPlane : flat;
    NCollection_IndexedDataMap<TopoDS_Shape, int, TopTools_ShapeMapHasher> group;
    int next = 1;
    for (const TopoDS_Shape& start : beside) {
        group.Add(start, next);
        for (const int number = next; next <= group.Extent(); ++next) {
            for (TopExp_Explorer at(group.FindKey(next), TopAbs_EDGE); at.More(); at.Next()) {
                if (through.Contains(at.Current())) {
                    group.Add(facesOf.FindFromKey(at.Current()).First(), number);
                    group.Add(facesOf.FindFromKey(at.Current()).Last(), number);
                }
            }
        }
    }
    for (const TopoDS_Shape& edge : inPlane) {
        const int* one = group.Seek(facesOf.FindFromKey(edge).First());
        const int* other = group.Seek(facesOf.FindFromKey(edge).Last());
        if (one != nullptr && other != nullptr && *one == *other) {
            flat.Add(edge);
        }
    }
    if (flat.IsEmpty()) {
        return base;
    }

    SharedCopy copy(solid, false);
    ShapeUpgrade_UnifySameDomain unifier(copy.Shape(), true, true, false);
    unifier.SetAngularTolerance(kFlat);
    for (int i = 1; i <= facesOf.Extent(); ++i) {
        if (!flat.Contains(facesOf.FindKey(i))) {
            unifier.KeepShape(copy.ModifiedShape(facesOf.FindKey(i)));
        }
    }
    for (int i = 1; i <= edgesOf.Extent(); ++i) {
        const NCollection_List<TopoDS_Shape>& around = edgesOf(i);
        if (keptVertices.Contains(edgesOf.FindKey(i)) ||
            std::none_of(around.begin(), around.end(),
                         [&flat](const TopoDS_Shape& edge) { return flat.Contains(edge); })) {
            unifier.KeepShape(copy.ModifiedShape(edgesOf.FindKey(i)));
        }
    }
    unifier.Build();
    NCollection_List<TopoDS_Shape> arguments;
    arguments.Append(solid);
    Handle(BRepTools_History) history = new BRepTools_History(arguments, copy);
    history->Merge(unifier.History());
    for (TopoDS_Edge& edge : base.edges) {
        if (edge.IsNull()) {
            continue;
        }
        const NCollection_List<TopoDS_Shape>& images = history->Modified(edge);
        if (!images.IsEmpty()) {
            edge = TopoDS::Edge(images.First());
        } else if (history->IsRemoved(edge)) {
            edge.Nullify();
        }
    }
    base.solid = unifier.Shape();
    base.history = history;
    base.merged = flat.Extent();
    return base;
}

// --- STEP import ---

namespace {

// A STEP file does not say which side of a closed surface is which side of a seam. OCCT leaves the
// check of that off, and can then take a face for the part of the surface that was cut away.
// `redrawn` ignores the plane curves of the file, and OCCT makes them from the 3D curves.
void prepareStepTransfer(STEPControl_Reader& reader, bool redrawn) {
    DE_ShapeFixParameters repairs = DESTEP_Parameters::GetDefaultShapeFixParameters();
    repairs.FixSeamMode = DE_ShapeFixParameters::FixMode::Fix;
    reader.SetShapeFixParameters(repairs);
    if (redrawn) {
        Handle(StepData_StepModel)::DownCast(reader.Model())
            ->InternalParameters.ReadSurfaceCurveMode =
            DESTEP_Parameters::ReadMode_SurfaceCurve_3DUse_Preferred;
    }
}

// If a face with a seam runs further than once around its surface. OCCT can move one side of a seam
// a period too far, and such a face covers its surface twice.
bool isOverlong(const TopoDS_Face& face) {
    bool hasSeam = false;
    for (TopExp_Explorer edges(face, TopAbs_EDGE); edges.More() && !hasSeam; edges.Next()) {
        hasSeam = BRep_Tool::IsClosed(TopoDS::Edge(edges.Current()), face);
    }
    if (!hasSeam) {
        return false;
    }
    TopLoc_Location location;
    const Handle(Geom_Surface)& surface = BRep_Tool::Surface(face, location);
    double low[2], high[2], first[2], last[2];
    surface->Bounds(low[0], high[0], low[1], high[1]);
    BRepTools::UVBounds(face, first[0], last[0], first[1], last[1]);
    const bool closed[2] = {surface->IsUClosed(), surface->IsVClosed()};
    return (closed[0] && last[0] - first[0] > 1.1 * (high[0] - low[0])) ||
           (closed[1] && last[1] - first[1] > 1.1 * (high[1] - low[1]));
}

struct FaceCount {
    int all = 0;
    int overlong = 0;
};

// Counts a face that an assembly uses many times once, because nested assemblies can use it more
// often than anyone can count.
void countFaces(const TopoDS_Shape& shape, std::unordered_set<const TopoDS_TShape*>& seen,
                FaceCount& count) {
    if (shape.IsNull() || !seen.insert(shape.TShape().get()).second) {
        return;
    }
    if (shape.ShapeType() == TopAbs_FACE) {
        ++count.all;
        count.overlong += isOverlong(TopoDS::Face(shape)) ? 1 : 0;
        return;
    }
    for (TopoDS_Iterator parts(shape); parts.More(); parts.Next()) {
        countFaces(parts.Value(), seen, count);
    }
}

FaceCount countFaces(const TopoDS_Shape& shape) {
    std::unordered_set<const TopoDS_TShape*> seen;
    FaceCount count;
    countFaces(shape, seen, count);
    return count;
}

// Reads the text once, and a second time from the 3D curves when a face is overlong. The second
// result must have each face of the first one, because OCCT leaves out a part that it cannot read.
// `read` gives a shape or a document with its count of faces, and `drop` gets the one that loses.
template <class Read, class Drop> auto readTwice(const Read& read, const Drop& drop) {
    const auto [result, faces] = read(false);
    if (faces.overlong == 0) {
        return result;
    }
    try {
        const auto [redrawn, redrawnFaces] = read(true);
        const bool better = redrawnFaces.all == faces.all && redrawnFaces.overlong < faces.overlong;
        drop(better ? result : redrawn);
        return better ? redrawn : result;
    } catch (const std::exception&) {
        return result;
    }
}

} // namespace

TopoDS_Shape readStep(const std::string& data) {
    const auto read = [&data](bool redrawn) {
        STEPControl_Reader reader;
        // Streams, not files: the standalone WASI build the crate embeds has no filesystem.
        std::istringstream stream(data);
        if (reader.ReadStream("import.step", stream) != IFSelect_RetDone) {
            throw std::runtime_error("importStep: failed to read STEP data");
        }
        prepareStepTransfer(reader, redrawn);
        reader.TransferRoots();
        if (reader.NbShapes() == 0) {
            throw std::runtime_error("importStep: no shapes found in STEP data");
        }
        const TopoDS_Shape shape = reader.OneShape();
        return std::make_pair(shape, countFaces(shape));
    };
    return readTwice(read, [](const TopoDS_Shape&) {});
}

Handle(TDocStd_Document)
    readStepDocument(const std::string& data, const Handle(TDocStd_Application) & app) {
    const auto read = [&](bool redrawn) {
        Handle(TDocStd_Document) doc;
        app->NewDocument("BinXCAF", doc);
        STEPCAFControl_Reader reader;
        reader.SetColorMode(true);
        reader.SetNameMode(true);
        reader.SetLayerMode(true);
        std::istringstream stream(data);
        if (reader.ReadStream("xcaf_import.step", stream) != IFSelect_RetDone) {
            app->Close(doc);
            throw std::runtime_error("xcafImportSTEP: read failed");
        }
        prepareStepTransfer(reader.ChangeReader(), redrawn);
        if (!reader.Transfer(doc)) {
            app->Close(doc);
            throw std::runtime_error("xcafImportSTEP: transfer failed");
        }
        return std::make_pair(doc, countFaces(reader.Reader().OneShape()));
    };
    return readTwice(read, [&app](const Handle(TDocStd_Document) & doc) { app->Close(doc); });
}

// --- STEP export ---

namespace {

std::string lowercase(const std::string& name) {
    std::string key;
    key.reserve(name.size());
    for (char c : name) {
        key += static_cast<char>(std::tolower(static_cast<unsigned char>(c)));
    }
    return key;
}

// AP214 is the IS edition, OCCT's default. AP242 is the only edition OCCT
// writes (DIS); "ap214is" and "ap242dis" are OCCT's own names for them.
DESTEP_Parameters::WriteMode_StepSchema stepSchema(const std::string& name, const char* op) {
    const std::string key = lowercase(name);
    static const std::pair<const char*, DESTEP_Parameters::WriteMode_StepSchema> kSchemas[] = {
        {"ap203", DESTEP_Parameters::WriteMode_StepSchema_AP203},
        {"ap214", DESTEP_Parameters::WriteMode_StepSchema_AP214IS},
        {"ap214is", DESTEP_Parameters::WriteMode_StepSchema_AP214IS},
        {"ap242", DESTEP_Parameters::WriteMode_StepSchema_AP242DIS},
        {"ap242dis", DESTEP_Parameters::WriteMode_StepSchema_AP242DIS},
    };
    for (const auto& schema : kSchemas) {
        if (key == schema.first) {
            return schema.second;
        }
    }
    throw std::runtime_error(std::string(op) + ": unknown STEP schema '" + name +
                             "' (expected AP203, AP214 or AP242)");
}

} // namespace

UnitsMethods_LengthUnit stepLengthUnit(const std::string& name, const char* op) {
    const std::string key = lowercase(name);
    static const std::pair<const char*, UnitsMethods_LengthUnit> kUnits[] = {
        {"mm", UnitsMethods_LengthUnit_Millimeter},
        {"millimeter", UnitsMethods_LengthUnit_Millimeter},
        {"millimetre", UnitsMethods_LengthUnit_Millimeter},
        {"cm", UnitsMethods_LengthUnit_Centimeter},
        {"centimeter", UnitsMethods_LengthUnit_Centimeter},
        {"centimetre", UnitsMethods_LengthUnit_Centimeter},
        {"m", UnitsMethods_LengthUnit_Meter},
        {"meter", UnitsMethods_LengthUnit_Meter},
        {"metre", UnitsMethods_LengthUnit_Meter},
        {"km", UnitsMethods_LengthUnit_Kilometer},
        {"kilometer", UnitsMethods_LengthUnit_Kilometer},
        {"kilometre", UnitsMethods_LengthUnit_Kilometer},
        {"in", UnitsMethods_LengthUnit_Inch},
        {"inch", UnitsMethods_LengthUnit_Inch},
        {"ft", UnitsMethods_LengthUnit_Foot},
        {"foot", UnitsMethods_LengthUnit_Foot},
        {"feet", UnitsMethods_LengthUnit_Foot},
        {"mi", UnitsMethods_LengthUnit_Mile},
        {"mile", UnitsMethods_LengthUnit_Mile},
        {"mil", UnitsMethods_LengthUnit_Mil},
        {"thou", UnitsMethods_LengthUnit_Mil},
        {"um", UnitsMethods_LengthUnit_Micron},
        {"micron", UnitsMethods_LengthUnit_Micron},
        {"micrometer", UnitsMethods_LengthUnit_Micron},
        {"micrometre", UnitsMethods_LengthUnit_Micron},
        {"uin", UnitsMethods_LengthUnit_Microinch},
        {"microinch", UnitsMethods_LengthUnit_Microinch},
    };
    for (const auto& unit : kUnits) {
        if (key == unit.first) {
            return unit.second;
        }
    }
    throw std::runtime_error(std::string(op) + ": unknown length unit '" + name +
                             "' (expected mm, cm, m, km, inch, ft, mi, mil, um or uin)");
}

StepWriteOptions stepWriteOptions(const std::string& unit, const std::string& schema,
                                  const char* op) {
    StepWriteOptions options;
    if (!unit.empty()) {
        options.unit = stepLengthUnit(unit, op);
    }
    if (!schema.empty()) {
        options.schema = stepSchema(schema, op);
    }
    return options;
}

namespace {

// DirectFaces rewrites elementary surfaces STEP cannot carry as stored, such as
// a cone whose ConicalSurface has a negative semi-angle; without it the cone's
// lateral face is dropped. The flags live on OCCT's process-wide "STEP"
// controller actor, which an XCAF export clears, so every writer sets them.
ShapeProcess::OperationsFlags stepShapeProcessFlags() {
    ShapeProcess::OperationsFlags flags;
    flags.set(ShapeProcess::Operation::DirectFaces);
    flags.set(ShapeProcess::Operation::SplitCommonVertex);
    return flags;
}

// Per-call writer parameters, so neither the unit nor the schema touches the
// process-wide "write.step.unit" and "write.step.schema" statics: each writer
// gets a fresh model that carries them, and the header's FILE_SCHEMA is read
// from it. The writer scales geometry into that unit from millimeters (the cascade
// unit), or for an XCAF document from the unit the document declares.
DESTEP_Parameters stepParameters(const StepWriteOptions& options) {
    DESTEP_Parameters params;
    params.InitFromStatic();
    params.WriteUnit = options.unit;
    params.WriteSchema = options.schema;
    return params;
}

} // namespace

std::string writeStep(const TopoDS_Shape& shape, const StepWriteOptions& options, const char* op) {
    STEPControl_Writer writer;
    writer.SetShapeProcessFlags(stepShapeProcessFlags());
    if (writer.Transfer(shape, STEPControl_AsIs, stepParameters(options)) != IFSelect_RetDone) {
        throw std::runtime_error(std::string(op) + ": transfer failed");
    }
    std::ostringstream oss;
    if (writer.WriteStream(oss) != IFSelect_RetDone) {
        throw std::runtime_error(std::string(op) + ": write failed");
    }
    return oss.str();
}

std::string writeStep(const Handle(TDocStd_Document) & doc, const StepWriteOptions& options,
                      const char* op) {
    STEPCAFControl_Writer writer;
    writer.SetColorMode(true);
    writer.SetNameMode(true);
    writer.SetShapeProcessFlags(stepShapeProcessFlags());
    if (!writer.Transfer(doc, stepParameters(options), STEPControl_AsIs)) {
        throw std::runtime_error(std::string(op) + ": transfer failed");
    }
    std::ostringstream oss;
    if (writer.WriteStream(oss) != IFSelect_RetDone) {
        throw std::runtime_error(std::string(op) + ": write failed");
    }
    return oss.str();
}

// --- glTF export ---

namespace {

RWMesh_NameFormat gltfNameFormat(const std::string& name, const char* op) {
    const std::string key = lowercase(name);
    static const std::pair<const char*, RWMesh_NameFormat> kFormats[] = {
        {"empty", RWMesh_NameFormat_Empty},
        {"product", RWMesh_NameFormat_Product},
        {"instance", RWMesh_NameFormat_Instance},
        {"instanceorproduct", RWMesh_NameFormat_InstanceOrProduct},
        {"productorinstance", RWMesh_NameFormat_ProductOrInstance},
        {"productandinstance", RWMesh_NameFormat_ProductAndInstance},
        {"productandinstanceandocaf", RWMesh_NameFormat_ProductAndInstanceAndOcaf},
    };
    for (const auto& format : kFormats) {
        if (key == format.first) {
            return format.second;
        }
    }
    throw std::runtime_error(std::string(op) + ": unknown glTF name format '" + name +
                             "' (expected empty, product, instance, instanceOrProduct, "
                             "productOrInstance, productAndInstance or productAndInstanceAndOcaf)");
}

} // namespace

GltfWriteOptions gltfWriteOptions(const std::string& unit, const std::string& nodeNameFormat,
                                  const std::string& meshNameFormat, bool forceUVExport,
                                  const char* op) {
    GltfWriteOptions options;
    if (!unit.empty()) {
        options.unit = stepLengthUnit(unit, op);
    }
    if (!nodeNameFormat.empty()) {
        options.nodeNameFormat = gltfNameFormat(nodeNameFormat, op);
    }
    if (!meshNameFormat.empty()) {
        options.meshNameFormat = gltfNameFormat(meshNameFormat, op);
    }
    options.forceUVExport = forceUVExport;
    return options;
}

void requireDeflections(double linearDeflection, double angularDeflection, const char* op) {
    if (!std::isfinite(linearDeflection) || linearDeflection < Precision::Confusion() ||
        !std::isfinite(angularDeflection) || angularDeflection < Precision::Angular()) {
        throw std::runtime_error(std::string(op) +
                                 ": the deflections must be finite, the linear one at least 1e-7 "
                                 "and the angular one at least 1e-12");
    }
}

void triangulate(const TopoDS_Shape& shape, double linearDeflection, double angularDeflection,
                 bool relative, const char* op) {
    requireDeflections(linearDeflection, angularDeflection, op);
    for (TopExp_Explorer ex(shape, TopAbs_FACE); ex.More(); ex.Next()) {
        TopLoc_Location location;
        const Handle(Poly_Triangulation)& mesh =
            BRep_Tool::Triangulation(TopoDS::Face(ex.Current()), location);
        if (!mesh.IsNull() && !mesh->Parameters().IsNull() &&
            mesh->Parameters()->Angle() > angularDeflection) {
            // The whole shape: an edge takes its points from the mesh of any face it still has.
            BRepTools::Clean(shape);
            break;
        }
    }
    const BRepMesh_IncrementalMesh mesher(shape, linearDeflection, relative, angularDeflection,
                                          false);
    if (!mesher.IsDone()) {
        throw std::runtime_error(std::string(op) + ": meshing failed");
    }
}

std::string writeGlb(const Handle(TDocStd_Document) & doc, double linDeflection,
                     double angDeflection, const GltfWriteOptions& options, const char* op) {
    requireDeflections(linDeflection, angDeflection, op);
    Handle(XCAFDoc_ShapeTool) shapeTool = XCAFDoc_DocumentTool::ShapeTool(doc->Main());
    NCollection_Sequence<TDF_Label> labels;
    shapeTool->GetFreeShapes(labels);
    for (int i = 1; i <= labels.Length(); ++i) {
        TopoDS_Shape shape;
        if (shapeTool->GetShape(labels.Value(i), shape)) {
            triangulate(shape, linDeflection, angDeflection, false, op);
        }
    }

    NCollection_IndexedDataMap<TCollection_AsciiString, TCollection_AsciiString> fileInfo;
    return writeToMemory(".glb", [&](const TCollection_AsciiString& url) {
        Handle(RWGltf_CafWriter) writer = new RWGltf_CafWriter(url, Standard_True);
        writer->SetTransformationFormat(RWGltf_WriterTrsfFormat_Compact);
        if (options.unit) {
            // Perform converts from the unit the document declares into this one, which
            // the converter takes as its size in meters.
            writer->ChangeCoordinateSystemConverter().SetOutputLengthUnit(
                UnitsMethods::GetLengthUnitScale(*options.unit, UnitsMethods_LengthUnit_Meter));
        }
        if (options.nodeNameFormat) {
            writer->SetNodeNameFormat(*options.nodeNameFormat);
        }
        if (options.meshNameFormat) {
            writer->SetMeshNameFormat(*options.meshNameFormat);
        }
        writer->SetForcedUVExport(options.forceUVExport);
        if (!writer->Perform(doc, fileInfo, Message_ProgressRange())) {
            throw std::runtime_error(std::string(op) + ": write failed");
        }
    });
}

int OcctKernel::registerLabel(XCAFDocRecord& record, const TDF_Label& label) {
    auto known = record.labelIds.find(label);
    if (known != record.labelIds.end()) {
        return known->second;
    }
    int facadeId = record.nextLabelId++;
    record.labelRegistry[facadeId] = label;
    record.labelIds.emplace(label, facadeId);
    return facadeId;
}

void OcctKernel::movePartGeometry(XCAFDocRecord& record, const TDF_Label& part,
                                  const TopoDS_Shape& own) {
    const Handle(XCAFDoc_ShapeTool) shapeTool = XCAFDoc_DocumentTool::ShapeTool(record.doc->Main());
    const Handle(XCAFDoc_ColorTool) colorTool = XCAFDoc_DocumentTool::ColorTool(record.doc->Main());
    const TDF_Label prototype = shapeTool->NewShape();
    shapeTool->SetShape(prototype, own);
    const auto copyColors = [&](const TDF_Label& from, const TDF_Label& to) {
        Quantity_Color color;
        for (const XCAFDoc_ColorType type :
             {XCAFDoc_ColorGen, XCAFDoc_ColorSurf, XCAFDoc_ColorCurv}) {
            if (colorTool->GetColor(from, type, color)) {
                colorTool->SetColor(to, color, type);
            }
        }
    };
    copyColors(part, prototype);
    // Sub-shape labels live under the part; re-register them under the new
    // prototype so their names, colors and facade tags follow the geometry.
    NCollection_Sequence<TDF_Label> subs;
    XCAFDoc_ShapeTool::GetSubShapes(part, subs);
    for (int i = 1; i <= subs.Length(); ++i) {
        TDF_Label oldSub = subs.Value(i);
        TopoDS_Shape subShape;
        TDF_Label newSub;
        if (!XCAFDoc_ShapeTool::GetShape(oldSub, subShape) ||
            !shapeTool->AddSubShape(prototype, subShape, newSub) || newSub.IsNull()) {
            continue;
        }
        Handle(TDataStd_Name) subName;
        if (oldSub.FindAttribute(TDataStd_Name::GetID(), subName)) {
            TDataStd_Name::Set(newSub, subName->Get());
        }
        copyColors(oldSub, newSub);
        const auto known = record.labelIds.find(oldSub);
        if (known != record.labelIds.end()) {
            const int tagId = known->second;
            record.labelIds.erase(known);
            record.labelIds.emplace(newSub, tagId);
            record.labelRegistry[tagId] = newSub;
        }
        oldSub.ForgetAllAttributes();
    }
    const TDF_Label ownComponent = shapeTool->AddComponent(part, prototype, TopLoc_Location());
    Handle(TDataStd_Name) name;
    if (part.FindAttribute(TDataStd_Name::GetID(), name)) {
        TDataStd_Name::Set(prototype, name->Get());
        TDataStd_Name::Set(ownComponent, name->Get());
    }
    // The part still stores its old geometry, so a following AddShape would find the
    // part for it and add it to itself. Store the compound now, the way UpdateAssemblies
    // does: SetShape would also walk every sub-shape again.
    TopoDS_Compound assembled;
    BRep_Builder builder;
    builder.MakeCompound(assembled);
    builder.Add(assembled, own);
    TNaming_Builder naming(part);
    naming.Generated(assembled);
    xcafMarkStale(record.staleAssemblies, part);
}

// --- MeshData implementation ---

MeshData::~MeshData() {
    std::free(positions);
    std::free(normals);
    std::free(uvs);
    std::free(indices);
    std::free(faceGroups);
    std::free(faceGroupsIndexed);
}

MeshData::MeshData(const MeshData& other)
    : positions(other.positions), normals(other.normals), uvs(other.uvs), indices(other.indices),
      faceGroups(other.faceGroups), faceGroupsIndexed(other.faceGroupsIndexed),
      positionCount(other.positionCount), normalCount(other.normalCount), uvCount(other.uvCount),
      indexCount(other.indexCount), faceGroupCount(other.faceGroupCount),
      faceGroupsIndexedCount(other.faceGroupsIndexedCount) {
    auto& mut = const_cast<MeshData&>(other);
    mut.positions = nullptr;
    mut.normals = nullptr;
    mut.uvs = nullptr;
    mut.indices = nullptr;
    mut.faceGroups = nullptr;
    mut.faceGroupsIndexed = nullptr;
}

uint32_t MeshData::getPositionsPtr() const {
    return static_cast<uint32_t>(reinterpret_cast<uintptr_t>(positions));
}

uint32_t MeshData::getNormalsPtr() const {
    return static_cast<uint32_t>(reinterpret_cast<uintptr_t>(normals));
}

uint32_t MeshData::getUvsPtr() const {
    return static_cast<uint32_t>(reinterpret_cast<uintptr_t>(uvs));
}

uint32_t MeshData::getIndicesPtr() const {
    return static_cast<uint32_t>(reinterpret_cast<uintptr_t>(indices));
}

uint32_t MeshData::getFaceGroupsPtr() const {
    return static_cast<uint32_t>(reinterpret_cast<uintptr_t>(faceGroups));
}

uint32_t MeshData::getFaceGroupsIndexedPtr() const {
    return static_cast<uint32_t>(reinterpret_cast<uintptr_t>(faceGroupsIndexed));
}

// --- TopologyIndex implementation ---

TopAbs_ShapeEnum parseShapeType(const std::string& name) {
    static const std::pair<const char*, TopAbs_ShapeEnum> kKinds[] = {
        {"vertex", TopAbs_VERTEX},       {"edge", TopAbs_EDGE},         {"wire", TopAbs_WIRE},
        {"face", TopAbs_FACE},           {"shell", TopAbs_SHELL},       {"solid", TopAbs_SOLID},
        {"compsolid", TopAbs_COMPSOLID}, {"compound", TopAbs_COMPOUND},
    };
    for (const auto& [key, kind] : kKinds) {
        if (name == key) {
            return kind;
        }
    }
    throw std::runtime_error("Unknown shape type: " + name);
}

const TopologyIndex::Map& TopologyIndex::of(TopAbs_ShapeEnum kind) {
    std::unique_ptr<Map>& held = maps_[static_cast<size_t>(kind)];
    if (!held) {
        // Filled before it is kept, so a throw partway leaves nothing behind for a
        // later call to read as the whole list.
        auto map = std::make_unique<Map>();
        TopExp::MapShapes(shape_, kind, *map);
        held = std::move(map);
    }
    return *held;
}

int TopologyIndex::positionOf(const TopoDS_Shape& s) {
    return s.IsNull() ? -1 : of(s.ShapeType()).FindIndex(s) - 1;
}

const TopologyIndex::Ancestors& TopologyIndex::ancestors(TopAbs_ShapeEnum sub,
                                                         TopAbs_ShapeEnum ancestor) {
    const int key = static_cast<int>(sub) * TopAbs_SHAPE + static_cast<int>(ancestor);
    auto held = ancestors_.find(key);
    if (held != ancestors_.end()) {
        return *held->second;
    }
    const Map& subs = of(sub);
    const Map& holders = of(ancestor);
    // An explorer visits a sub-shape once per occurrence (a seam edge twice in its face),
    // so each remembers the last holder that named it. Holders are walked in position
    // order, so each sub-shape's holders come out ascending.
    std::vector<std::pair<int, int>> heldBy;
    std::vector<int> counts(static_cast<size_t>(subs.Extent()), 0);
    std::vector<int> lastHolder(static_cast<size_t>(subs.Extent()), -1);
    for (int a = 0; a < holders.Extent(); a++) {
        for (TopExp_Explorer ex(holders.FindKey(a + 1), sub); ex.More(); ex.Next()) {
            const int at = subs.FindIndex(ex.Current()) - 1;
            if (at < 0) {
                throw std::runtime_error(
                    "a sub-shape's holder holds a sub-shape its shape does not");
            }
            if (lastHolder[static_cast<size_t>(at)] != a) {
                lastHolder[static_cast<size_t>(at)] = a;
                heldBy.emplace_back(at, a);
                counts[static_cast<size_t>(at)]++;
            }
        }
    }
    auto built = std::make_unique<Ancestors>();
    built->offsets.assign(static_cast<size_t>(subs.Extent()) + 1, 0);
    for (size_t i = 0; i < counts.size(); i++) {
        built->offsets[i + 1] = built->offsets[i] + counts[i];
    }
    built->values.resize(heldBy.size());
    std::vector<int> next(built->offsets.begin(), built->offsets.end() - 1);
    for (const auto& [at, a] : heldBy) {
        built->values[static_cast<size_t>(next[static_cast<size_t>(at)]++)] = a;
    }
    return *ancestors_.emplace(key, std::move(built)).first->second;
}

// --- OcctKernel implementation ---

OcctKernel::OcctKernel() {
    OSD::SetSignal(false);
}

OcctKernel::~OcctKernel() {
    releaseAll();
}

uint32_t OcctKernel::store(const TopoDS_Shape& shape) {
    uint32_t id = nextId_++;
    arena_.emplace(id, ArenaEntry{shape, nullptr});
    return id;
}

OcctKernel::BatchScope::BatchScope(OcctKernel& kernel, size_t expected) : kernel_(kernel) {
    ids_.reserve(expected);
}

OcctKernel::BatchScope::~BatchScope() {
    for (uint32_t id : ids_) {
        kernel_.arena_.erase(id);
    }
}

uint32_t OcctKernel::BatchScope::add(const TopoDS_Shape& shape) {
    uint32_t id = kernel_.store(shape);
    try {
        ids_.push_back(id);
    } catch (...) {
        // The shape is stored but unrecorded, so the destructor would not see
        // it. Enumerators reserve nothing, so this growth can throw.
        kernel_.arena_.erase(id);
        throw;
    }
    return id;
}

std::vector<uint32_t> OcctKernel::BatchScope::take() {
    std::vector<uint32_t> taken = std::move(ids_);
    ids_.clear();
    return taken;
}

namespace {

template <class Arena> auto& arenaEntry(Arena& arena, uint32_t id) {
    auto it = arena.find(id);
    if (it == arena.end()) {
        throw std::runtime_error("Invalid shape ID: " + std::to_string(id));
    }
    return it->second;
}

} // namespace

const TopoDS_Shape& OcctKernel::get(uint32_t id) const {
    return arenaEntry(arena_, id).shape;
}

TopologyIndex& OcctKernel::keptTopology(uint32_t id) {
    auto& entry = arenaEntry(arena_, id);
    if (!entry.topology) {
        entry.topology = std::make_unique<TopologyIndex>(entry.shape);
    }
    return *entry.topology;
}

TopologyIndex& OcctKernel::topologyFor(uint32_t id, TopologyIndex& scratch) {
    const auto& kept = arenaEntry(arena_, id).topology;
    return kept ? *kept : scratch;
}

// A profile face whose normal opposes the sweep direction yields an inside-out
// (negative-volume) solid. Upstream OpenCascade's boolean tolerated these, but
// occt-wasm's strict BOP rejects them (returns empty) -- notably for engraved
// text, where glyph faces carry arbitrary winding. Reverse any negative-volume
// solid to outward orientation, recursing into compounds so multi-shell sweep
// results (e.g. a compound profile) are normalized member by member.
TopoDS_Shape OcctKernel::normalizeSolidOrientation(const TopoDS_Shape& shape) {
    if (shape.ShapeType() == TopAbs_SOLID) {
        GProp_GProps props;
        BRepGProp::VolumeProperties(shape, props);
        if (props.Mass() < 0.0) {
            TopoDS_Shape reversed = shape;
            reversed.Reverse();
            return reversed;
        }
        return shape;
    }
    if (shape.ShapeType() == TopAbs_COMPOUND) {
        TopoDS_Compound rebuilt;
        BRep_Builder builder;
        builder.MakeCompound(rebuilt);
        for (TopoDS_Iterator it(shape); it.More(); it.Next()) {
            builder.Add(rebuilt, normalizeSolidOrientation(it.Value()));
        }
        return rebuilt;
    }
    return shape;
}

// Shared mesh builder for tessellate() and tessellateRelative(). `relative`
// selects per-edge size-relative deflection vs. absolute.
MeshData OcctKernel::buildMeshData(uint32_t id, double linearDeflection, double angularDeflection,
                                   bool relative) {
    const TopoDS_Shape& shape = get(id);
    TopologyIndex scratch(shape);
    TopologyIndex& index = topologyFor(id, scratch);
    triangulate(shape, linearDeflection, angularDeflection, relative, "tessellate");

    // Cache each face's triangulation during this single traversal so the fill
    // pass below reuses it instead of re-exploring the shape and re-fetching
    // every triangulation handle a second time.
    struct FaceEntry {
        Handle(Poly_Triangulation) tri;
        TopLoc_Location loc;
        TopoDS_Face face;
    };
    std::vector<FaceEntry> faces;

    int totalNodes = 0;
    int totalTris = 0;
    for (TopExp_Explorer ex(shape, TopAbs_FACE); ex.More(); ex.Next()) {
        const TopoDS_Face& face = TopoDS::Face(ex.Current());
        TopLoc_Location loc;
        auto tri = BRep_Tool::Triangulation(face, loc);
        if (tri.IsNull())
            continue;
        totalNodes += tri->NbNodes();
        totalTris += tri->NbTriangles();
        faces.push_back({tri, loc, face});
    }
    int totalFaces = static_cast<int>(faces.size());

    MeshData result;
    result.positionCount = totalNodes * 3;
    result.normalCount = totalNodes * 3;
    result.uvCount = totalNodes * 2;
    result.indexCount = totalTris * 3;

    result.positions = static_cast<float*>(std::malloc(result.positionCount * sizeof(float)));
    result.normals = static_cast<float*>(std::malloc(result.normalCount * sizeof(float)));
    result.uvs = static_cast<float*>(std::malloc(result.uvCount * sizeof(float)));
    result.indices = static_cast<uint32_t*>(std::malloc(result.indexCount * sizeof(uint32_t)));
    result.faceGroupCount = totalFaces * 3;
    result.faceGroups = static_cast<int32_t*>(std::malloc(result.faceGroupCount * sizeof(int32_t)));
    result.faceGroupsIndexedCount = totalFaces;
    result.faceGroupsIndexed =
        static_cast<int32_t*>(std::malloc(result.faceGroupsIndexedCount * sizeof(int32_t)));

    if ((!result.positions && result.positionCount > 0) ||
        (!result.normals && result.normalCount > 0) || (!result.uvs && result.uvCount > 0) ||
        (!result.indices && result.indexCount > 0) ||
        (!result.faceGroups && result.faceGroupCount > 0) ||
        (!result.faceGroupsIndexed && result.faceGroupsIndexedCount > 0)) {
        throw std::runtime_error("tessellate: memory allocation failed");
    }

    int vertexOffset = 0;
    int triOffset = 0;
    int faceGroupIdx = 0;

    for (const auto& entry : faces) {
        const TopoDS_Face& face = entry.face;
        const TopLoc_Location& loc = entry.loc;
        Handle(Poly_Triangulation) tri = entry.tri;

        const auto& trsf = loc.Transformation();
        bool identityLoc = loc.IsIdentity();
        int nbNodes = tri->NbNodes();
        int nbTri = tri->NbTriangles();

        if (identityLoc) {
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

        bool hasUV = tri->HasUVNodes();
        for (int i = 1; i <= nbNodes; i++) {
            int uvBase = (vertexOffset + i - 1) * 2;
            if (hasUV) {
                const gp_Pnt2d& uv = tri->UVNode(i);
                result.uvs[uvBase + 0] = static_cast<float>(uv.X());
                result.uvs[uvBase + 1] = static_cast<float>(uv.Y());
            } else {
                result.uvs[uvBase + 0] = 0.0f;
                result.uvs[uvBase + 1] = 0.0f;
            }
        }

        // Triangulation normals are surface normals: ComputeNormals ignores the
        // face orientation, and the Poly_Triangulation is shared by every face
        // using this surface, so the flip must happen here, not in the cache.
        bool isReversed = (face.Orientation() == TopAbs_REVERSED);
        if (!tri->HasNormals()) {
            BRepLib_ToolTriangulatedShape::ComputeNormals(face, tri);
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
            if (!identityLoc) {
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

            if (isReversed) {
                int tmp = n1;
                n1 = n2;
                n2 = tmp;
            }

            result.indices[triOffset + 0] = static_cast<uint32_t>(n1 - 1 + vertexOffset);
            result.indices[triOffset + 1] = static_cast<uint32_t>(n2 - 1 + vertexOffset);
            result.indices[triOffset + 2] = static_cast<uint32_t>(n3 - 1 + vertexOffset);
            triOffset += 3;
        }

        int faceTriStart = triOffset - nbTri * 3;
        int faceHash = static_cast<int>(TopTools_ShapeMapHasher{}(face) % 2147483647);
        result.faceGroups[faceGroupIdx + 0] = faceTriStart;
        result.faceGroups[faceGroupIdx + 1] = nbTri * 3;
        result.faceGroups[faceGroupIdx + 2] = faceHash;
        // A face under two parents gets one group for each visit, both with the same position.
        result.faceGroupsIndexed[faceGroupIdx / 3] = index.positionOf(face);
        faceGroupIdx += 3;

        vertexOffset += nbNodes;
    }

    return result;
}

// --- MeshBatchData implementation ---

MeshBatchData::~MeshBatchData() {
    std::free(positions);
    std::free(normals);
    std::free(indices);
    std::free(shapeOffsets);
}

MeshBatchData::MeshBatchData(const MeshBatchData& other)
    : positions(other.positions), normals(other.normals), indices(other.indices),
      shapeOffsets(other.shapeOffsets), positionCount(other.positionCount),
      normalCount(other.normalCount), indexCount(other.indexCount), shapeCount(other.shapeCount) {
    auto& mut = const_cast<MeshBatchData&>(other);
    mut.positions = nullptr;
    mut.normals = nullptr;
    mut.indices = nullptr;
    mut.shapeOffsets = nullptr;
}

uint32_t MeshBatchData::getPositionsPtr() const {
    return static_cast<uint32_t>(reinterpret_cast<uintptr_t>(positions));
}

uint32_t MeshBatchData::getNormalsPtr() const {
    return static_cast<uint32_t>(reinterpret_cast<uintptr_t>(normals));
}

uint32_t MeshBatchData::getIndicesPtr() const {
    return static_cast<uint32_t>(reinterpret_cast<uintptr_t>(indices));
}

uint32_t MeshBatchData::getShapeOffsetsPtr() const {
    return static_cast<uint32_t>(reinterpret_cast<uintptr_t>(shapeOffsets));
}

// --- EdgeData implementation ---

EdgeData::~EdgeData() {
    std::free(points);
    std::free(edgeGroups);
    std::free(edgeGroupsIndexed);
}

EdgeData::EdgeData(const EdgeData& other)
    : points(other.points), edgeGroups(other.edgeGroups),
      edgeGroupsIndexed(other.edgeGroupsIndexed), pointCount(other.pointCount),
      edgeGroupCount(other.edgeGroupCount), edgeGroupsIndexedCount(other.edgeGroupsIndexedCount) {
    auto& mut = const_cast<EdgeData&>(other);
    mut.points = nullptr;
    mut.edgeGroups = nullptr;
    mut.edgeGroupsIndexed = nullptr;
}

uint32_t EdgeData::getPointsPtr() const {
    return static_cast<uint32_t>(reinterpret_cast<uintptr_t>(points));
}

uint32_t EdgeData::getEdgeGroupsPtr() const {
    return static_cast<uint32_t>(reinterpret_cast<uintptr_t>(edgeGroups));
}

uint32_t EdgeData::getEdgeGroupsIndexedPtr() const {
    return static_cast<uint32_t>(reinterpret_cast<uintptr_t>(edgeGroupsIndexed));
}
