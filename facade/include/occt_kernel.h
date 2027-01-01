#pragma once

#include <array>
#include <cstdint>
#include <functional>
#include <initializer_list>
#include <map>
#include <memory>
#include <optional>
#include <string>
#include <unordered_map>
#include <unordered_set>
#include <utility>
#include <vector>

#include <BRepBuilderAPI_MakeShape.hxx>
#include <BRepBuilderAPI_ModifyShape.hxx>
#include <BRepTools_History.hxx>
#include <BRepTools_Modifier.hxx>
#include <DESTEP_Parameters.hxx>
#include <GeomAbs_JoinType.hxx>
#include <Geom_BSplineCurve.hxx>
#include <NCollection_IndexedMap.hxx>
#include <NCollection_List.hxx>
#include <RWMesh_NameFormat.hxx>
#include <TCollection_AsciiString.hxx>
#include <TDF_Label.hxx>
#include <TDocStd_Application.hxx>
#include <TDocStd_Document.hxx>
#include <TopAbs_ShapeEnum.hxx>
#include <TopTools_ShapeMapHasher.hxx>
#include <TopoDS_Edge.hxx>
#include <TopoDS_Shape.hxx>
#include <UnitsMethods_LengthUnit.hxx>
#include <gp_Pnt.hxx>
#include <gp_Trsf.hxx>
#include <gp_Vec.hxx>

class BRepOffset_MakeOffset;
class BRepOffsetAPI_DraftAngle;
class BRepOffsetAPI_MakeThickSolid;
class BRepOffsetAPI_ThruSections;
class Bnd_Box;
class Standard_Failure;
class BRepTools_History;
class GProp_GProps;
class gp_Dir;
class gp_Pln;
class XCAFDoc_ShapeTool;

// XCAF helpers (defined in kernel.cpp, used by generated xcaf methods)
const Handle(TDocStd_Application) & getXCAFApp();
TDF_Label lookupLabel(const std::map<int, TDF_Label>& registry, int labelId);
// True when `target` is `item`, or sits inside it through references and components.
bool xcafContains(const TDF_Label& item, const TDF_Label& target);
// True when a component made from `shape` would put `target` inside itself. It follows
// the search XCAFDoc_ShapeTool::AddShape makes for labels to reuse. When `target` is a
// part whose geometry is about to move to a prototype, a match with `target` itself
// stands for that prototype.
bool xcafShapeHolds(const XCAFDoc_ShapeTool& shapeTool, const TopoDS_Shape& shape,
                    const TDF_Label& target, bool targetMovesItsGeometry);
// The geometry of `label` if it is a part that has any, which has to move to a part of its
// own before the label can take components. A null shape otherwise.
TopoDS_Shape xcafGeometryToMove(const TDF_Label& label);
// A rigid placement from a 3x4 row-major matrix. Throws for a scale, a shear or a mirror.
gp_Trsf xcafRigidPlacement(const std::array<double, 12>& matrix, const char* op);
// What a component made from `shape` places. A compound that the document does not hold,
// with one member that is no compound or compsolid, stands for that member if neither has
// a location, because a split only adds an assembly level around it. Storing the compound as
// one part instead is no answer: a STEP file then holds the member's geometry again for
// each compound around it. A member with a location keeps the split, because addShape
// would need a second, located label for it, which a STEP file places a second time. A
// location that moves nothing counts as none: OCCT's split writes one into the compound it
// is given, so the answer would otherwise depend on where the compound had been before.
TopoDS_Shape xcafSoleMember(const XCAFDoc_ShapeTool& shapeTool, const TopoDS_Shape& shape);
// What addShape adds for `shape`. The document holds no label for a compound that
// addChild placed as its member, so adding that compound would store its geometry a second
// time. It stands for the member again, also when it is moved. The member takes the
// compound's location and not its own, which a split elsewhere can write. `wrappers` holds
// those compounds without a location.
TopoDS_Shape
xcafStandIn(const XCAFDoc_ShapeTool& shapeTool,
            const NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher>& wrappers,
            const TopoDS_Shape& shape);
// XCAFDoc_ShapeTool::AddShape with a compound split into an assembly. For a shape the
// document already holds it skips OCCT's prepare step, which changes nothing in what is
// found, walks a shared nest of compounds once for each use, and rewrites the caller's
// compounds in place.
TDF_Label xcafAddAsAssembly(XCAFDoc_ShapeTool& shapeTool, const TopoDS_Shape& shape);
// An assembly stores a compound of its components. The facade rebuilds a compound when
// something reads it, not after every component. `stale` holds the assemblies whose
// compound is out of date. With an assembly it holds every assembly above it, so a label
// that is not in `stale` has nothing stale inside.
//
// Call after `assembly` gains a component.
void xcafMarkStale(std::unordered_set<TDF_Label>& stale, const TDF_Label& assembly);
// Call before the shape of `label` is read.
void xcafUpdate(std::unordered_set<TDF_Label>& stale, const TDF_Label& label);
// Call before a writer reads the document.
void xcafUpdateAll(std::unordered_set<TDF_Label>& stale);
// Call before XCAFDoc_ShapeTool::AddShape, which reuses labels by shape: it must not
// reuse an assembly through a compound that no longer describes it.
void xcafUpdateBeforeAddShape(const XCAFDoc_ShapeTool& shapeTool,
                              std::unordered_set<TDF_Label>& stale, const TopoDS_Shape& shape);

// OCCT's pipe sweeps do not check their inputs, and a Release build has none of OCCT's own
// guards: a null shape, or a wire with no edge, a degenerate edge or no length, can be a
// WASM trap. Call these before the shapes reach MakePipe or MakePipeShell.
// A spine, or an auxiliary spine: `what` names it in the error.
void requireSweepWire(const TopoDS_Shape& wire, const char* op, const char* what);
// A profile, which may be any shape. No wire in it may be empty and no edge degenerate;
// a profile that is itself a wire or an edge also needs a length.
void requireSweepProfile(const TopoDS_Shape& profile, const char* op);
// The most spans a sweep of `profile` can be allowed. OCCT sizes a buffer as spans times
// coefficients times the section's poles, in doubles, and the byte count wraps in 32 bits:
// past that, the write runs over other memory and every later call fails.
int sweepSegmentLimit(const TopoDS_Shape& profile);

// Gives each edge the curve inside its Geom_TrimmedCurve, over the same range, so no pcurve
// or parameter changes. GTransform wraps every edge curve in one. Where a fillet ends, OCCT
// casts the next edge's curve to a spline without looking inside a wrapper
// (ChFi3d_Builder_C1), and can then take far too much material away. It changes the edges of
// `shape` themselves, so give it only a shape that shares no edge with another.
void unwrapEdgeCurves(const TopoDS_Shape& shape);
// A compound that wraps a single shape, at any depth, stands for that shape. A boolean
// result can be such a compound, and OCCT's offset builders give a shell back for one.
TopoDS_Shape soleMember(const TopoDS_Shape& shape);
// OCCT's offset builders can report success and hold no shape, or an empty one.
const TopoDS_Shape& requireShape(const TopoDS_Shape& shape, const char* op);
// Every hash the facade reports is a remainder by this bound, and a zero divisor traps.
void requireHashUpperBound(int hashUpperBound);
// The text of an error that names its operation. OCCT raises some failures with no text, and
// an error that reads "shell: " says nothing, so the text is then the name of the exception.
std::string failureMessage(const char* op, const Standard_Failure& failure);
// Throw an error that names `op` and `param` when a number is NaN or infinite. `requireNumber`
// lets an infinite one through.
void requireFinite(const char* op, std::initializer_list<std::pair<const char*, double>> params);
void requireFinite(const char* op, const char* param, const std::vector<double>& values);
void requireNumber(const char* op, const char* param, double value);
// Adds a face of `solid` to a draft. Throws an error that names `op` and the face when OCCT cannot
// draft it.
void addDraftFace(BRepOffsetAPI_DraftAngle& maker, const TopoDS_Shape& solid,
                  const TopoDS_Shape& face, uint32_t faceId, const gp_Dir& pull, double angle,
                  const gp_Pln& neutralPlane, const char* op);
// An inward shell, offset or thicken of a solid that reaches past the middle of a thin part can
// leave a solid with no volume, the input as it was, or a solid that is not valid. `depth` is how
// far the walls move inward. A move outward (not above 0) can only fail by a result that is not
// valid.
const TopoDS_Shape& requireInwardResult(const TopoDS_Shape& result, const TopoDS_Shape& input,
                                        double depth, const char* op);
// Builds the shell of `solid` less `openFaces` into `maker`, `thickness` inward (outward when
// negative), or throws an error that names `op`. An inward shell that fails where the same shell
// at a hundredth of the depth builds says that the depth is too large for the solid.
void buildThickSolid(BRepOffsetAPI_MakeThickSolid& maker, const TopoDS_Shape& solid,
                     const NCollection_List<TopoDS_Shape>& openFaces, double thickness,
                     double tolerance, GeomAbs_JoinType join, const char* op);
// The shell of `solid` less `openFaces`, as `buildThickSolid` builds it. OCCT cannot build an
// outward shell around a concave edge, so there the shell is cut from the offset of the solid
// when every open face is a flat face of the solid, no part of the solid reaches past its plane,
// and no other face lies on it. Throws for a result that is not valid.
TopoDS_Shape thickSolid(const TopoDS_Shape& solid, const NCollection_List<TopoDS_Shape>& openFaces,
                        double thickness, double tolerance, GeomAbs_JoinType join, const char* op);

// Moves `faces` of `solid` along their outward normals, each by its entry in `distances`, and
// every other face by `others`. A negative distance moves a face into the material. The faces
// around a moved face extend or trim to meet it, as BRepOffset_MakeOffset builds it with the
// Intersection join. A face's distance spreads to the faces tangent to it, so faces of one
// tangent chain must have the same distance. When no face moves, the result is `solid` with no
// history. Errors name `op`, and name a face by its entry in `faceIds`.
class FaceOffset final : public BRepBuilderAPI_MakeShape {
  public:
    FaceOffset(const TopoDS_Shape& solid, const std::vector<uint32_t>& faceIds,
               const std::vector<TopoDS_Shape>& faces, const std::vector<double>& distances,
               double others, double tolerance, const char* op);
    ~FaceOffset() override;
    FaceOffset(const FaceOffset&) = delete;
    FaceOffset& operator=(const FaceOffset&) = delete;

    const NCollection_List<TopoDS_Shape>& Generated(const TopoDS_Shape& shape) override;
    const NCollection_List<TopoDS_Shape>& Modified(const TopoDS_Shape& shape) override;
    bool IsDeleted(const TopoDS_Shape& shape) override;

  private:
    std::unique_ptr<BRepOffset_MakeOffset> offset_;
};

// Stretches `shape` at a plane: the part on the `normal` side of the plane through `origin`
// moves by `distance` along `normal`, and the faces that cross the plane get longer or shorter
// to stay joined to it. A negative distance removes a slab of that thickness behind the plane.
// The shape between the plane and its moved copy must be a prism along `normal`: each face there
// must be a plane parallel to it, a cylinder with its axis along it, or an extrusion along it.
// The topology does not change, and the history maps each sub-shape to one sub-shape. When
// `distance` is 0, the result is `shape` with no history.
//
// The face form moves `face`, a planar face of `shape`, by `distance` along its outward normal.
// It cuts at the prism section behind the face that is nearest to it, so everything between
// the face and that section moves with the face. A negative distance skips a section that is not
// longer than the distance. Errors name `op`, and name the face `faceId`.
class Stretch final : public BRepBuilderAPI_ModifyShape {
  public:
    Stretch(const TopoDS_Shape& shape, const gp_Pnt& origin, const gp_Vec& normal, double distance,
            const char* op);
    Stretch(const TopoDS_Shape& shape, const TopoDS_Shape& face, uint32_t faceId, double distance,
            const char* op);

    const NCollection_List<TopoDS_Shape>& Modified(const TopoDS_Shape& shape) override;

  private:
    bool moved_ = false;
};

// Cuts a round channel along each edge: the solid less everything within `radius` of the
// edges, as a circle swept along them would cut it. Edges that meet in pairs are swept as one
// chain with mitered corners, so a pocket's rim comes out sharp at its inner corners. Where a
// chain ends against a flat face that its edge runs into at a slant, the scoop runs on to that
// face, within the face, and no further. Other ends are square. It throws where the scoop would
// cross itself, and for an edge with a corner inside it.
TopoDS_Shape coveEdges(const TopoDS_Shape& solid, const std::vector<TopoDS_Shape>& edges,
                       double radius);

// STL bytes to a face soup, as StlAPI_Reader reads a file; a null shape on failure.
TopoDS_Shape readStl(const std::string& data);

// Mass properties that stay accurate on freeform faces. BRepGProp's default
// fixed-order Gauss quadrature can be off by percent on BSpline geometry, so
// those faces integrate adaptively; elementary faces keep the exact fast path.
void volumeProperties(const TopoDS_Shape& shape, GProp_GProps& props);
// The parameter of the point of `curve` between `first` and `last` that is nearest to `point`.
double nearestParameter(const Handle(Geom_Curve) & curve, double first, double last,
                        const gp_Pnt& point);
void surfaceProperties(const TopoDS_Shape& shape, GProp_GProps& props);

// Adds a loft's sections to `maker`. A closed loft lists its first wire again at
// the end; when its sections all have the same number of edges, each is added
// starting where the one before it does, as ThruSections can twist them.
void addLoftSections(BRepOffsetAPI_ThruSections& maker, const std::vector<TopoDS_Shape>& wires);

// ShapeUpgrade_UnifySameDomain's controls. Zero tolerances keep its defaults.
struct UnifyOptions {
    double linearTolerance = 0.0;
    double angularTolerance = 0.0;
    bool concatBSplines = false;
};

// ShapeUpgrade_UnifySameDomain on a copy of `shape`'s topology. The merge writes
// pcurves and parameter ranges into the edges it is given, even in its safe input
// mode, and a boolean's result shares every face and edge it did not touch with
// its operands, so a merge in place corrupts shapes the caller still holds (#462).
// When nothing merges, the result is `shape` itself. `history`, when not null,
// maps `shape`'s sub-shapes to the result's.
TopoDS_Shape unifyCopy(const TopoDS_Shape& shape, const UnifyOptions& options,
                       Handle(BRepTools_History) * history);

// `shape` with a line on each straight edge that carries a Bezier or BSpline of
// degree 1 instead, as every straight edge a ruled loft makes does. OCCT picks
// its exact line solutions by curve type, so such an edge sends each intersection
// it is part of down the general numeric path. `shape` itself when it has none.
TopoDS_Shape straightenEdges(const TopoDS_Shape& shape);

// A built loft with its edges straightened, and the loft's history in terms of
// that result.
class StraightenedLoft final : public BRepBuilderAPI_MakeShape {
  public:
    explicit StraightenedLoft(BRepOffsetAPI_ThruSections& loft);

    const NCollection_List<TopoDS_Shape>& Generated(const TopoDS_Shape& shape) override;
    const NCollection_List<TopoDS_Shape>& Modified(const TopoDS_Shape& shape) override;
    bool IsDeleted(const TopoDS_Shape& shape) override;
    const TopoDS_Shape& FirstShape() const {
        return first_;
    }
    const TopoDS_Shape& LastShape() const {
        return last_;
    }

  private:
    TopoDS_Shape image(const TopoDS_Shape& shape) const;
    const NCollection_List<TopoDS_Shape>& images(const NCollection_List<TopoDS_Shape>& shapes);

    BRepOffsetAPI_ThruSections& loft_;
    std::unique_ptr<BRepTools_Modifier> modifier_;
    NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher> lofted_;
    TopoDS_Shape first_, last_;
};

// Surface-tight bounds. BRepBndLib::AddOptimal can stop short of a BSpline
// surface's extreme (its sampling skips the cell that holds it), so each
// BSpline/Bezier face's extremes are certified against its control net.
void addPreciseBounds(const TopoDS_Shape& shape, Bnd_Box& box, bool useTriangulation);

// How a STEP file is written. The defaults are what exportStep writes.
struct StepWriteOptions {
    UnitsMethods_LengthUnit unit = UnitsMethods_LengthUnit_Millimeter;
    DESTEP_Parameters::WriteMode_StepSchema schema =
        DESTEP_Parameters::WriteMode_StepSchema_AP214IS;
};

// The points of `flat` (x, y, z, ...) without each point that repeats the one before it.
std::vector<gp_Pnt> distinctPoints(const std::vector<double>& flat);
// The cubic through each point. Null when OCCT finds none.
Handle(Geom_BSplineCurve) cubicThrough(const std::vector<gp_Pnt>& points);
// The same, but it stays near the straight line where a long gap follows close points. There, a
// curve through the points alone can swing far to the side.
Handle(Geom_BSplineCurve) calmCubic(const std::vector<gp_Pnt>& points);
// If `curve` is much longer than the calm cubic through the same points.
bool swings(const Handle(Geom_BSplineCurve) & curve, const Handle(Geom_BSplineCurve) & calm);

// The solid for a fillet, and how its shapes come from the solid that came in. `history` is null
// when they are the same solid.
struct FilletBase {
    TopoDS_Shape solid;
    Handle(BRepTools_History) history;
    // The edges to round, on `solid`. A flat edge is null, because it has nothing to round.
    std::vector<TopoDS_Edge> edges;
    int merged = 0; // How many flat edges are gone.
};
// Removes flat edges before a fillet of `edges`. The two faces of a flat edge are parts of one
// plane, as between two triangles of a mesh, or of one cylinder.
//
// Where one of them ends at a corner of the fillet, or the fillet reaches it, OCCT often builds a
// wrong blend or stops with a WASM trap. `InReach` removes these edges. `InPlanes` keeps those of a
// cylinder, because OCCT cannot round each whole cylinder. `Beside` removes all the flat edges in
// the planes beside the fillet.
//
// Edges that go on in one line where a flat edge ended become one edge, when their radii are the
// same. A piece that is shorter than the radius also gives a wrong blend.
enum class FlatEdges { InReach, InPlanes, Beside };
FilletBase mergeFlatEdges(const TopoDS_Shape& solid, const std::vector<TopoDS_Edge>& edges,
                          const std::vector<double>& starts, const std::vector<double>& ends,
                          FlatEdges which);

// A length unit name for STEP export ("mm", "inch", ...), case-insensitive.
UnitsMethods_LengthUnit stepLengthUnit(const std::string& name, const char* op);

// The shape, or the XCAF document, that STEP text describes.
TopoDS_Shape readStep(const std::string& data);
Handle(TDocStd_Document)
    readStepDocument(const std::string& data, const Handle(TDocStd_Application) & app);

// A length unit name and an application protocol name ("AP203", "AP214",
// "AP242") for STEP export, case-insensitive; an empty name keeps the default.
StepWriteOptions stepWriteOptions(const std::string& unit, const std::string& schema,
                                  const char* op);

// STEP text for a shape or an XCAF document, written as `options` asks.
std::string writeStep(const TopoDS_Shape& shape, const StepWriteOptions& options, const char* op);
std::string writeStep(const Handle(TDocStd_Document) & doc, const StepWriteOptions& options,
                      const char* op);

// How an XCAF document is written as glTF. An option left empty keeps what
// RWGltf_CafWriter does by default, which is what xcafExportGLB writes.
struct GltfWriteOptions {
    // The unit the GLB's lengths are written in; the writer's default is meters.
    std::optional<UnitsMethods_LengthUnit> unit;
    std::optional<RWMesh_NameFormat> nodeNameFormat;
    std::optional<RWMesh_NameFormat> meshNameFormat;
    bool forceUVExport = false;
};

// A length unit name (as for STEP) and node and mesh name format names
// ("product", "productAndInstance", ...) for glTF export, case-insensitive;
// an empty name keeps the writer's default.
GltfWriteOptions gltfWriteOptions(const std::string& unit, const std::string& nodeNameFormat,
                                  const std::string& meshNameFormat, bool forceUVExport,
                                  const char* op);

// BRepMesh has the same lower limits, but a NaN passes them and can keep it running forever. A
// method that meshes a list calls this first, so that an empty list refuses the same values.
void requireDeflections(double linearDeflection, double angularDeflection, const char* op);

// Triangulates `shape` in place, and keeps the mesh it holds when that is fine enough. Every
// method that needs a mesh calls this and not BRepMesh_IncrementalMesh, which compares only the
// linear deflection of a stored mesh and returns one with a coarser angle as it is. A mesh read
// from a file does not tell its angle, so it counts as fine enough.
void triangulate(const TopoDS_Shape& shape, double linearDeflection, double angularDeflection,
                 bool relative, const char* op);

// GLB bytes for an XCAF document: tessellates its free shapes, then writes the
// document as `options` asks.
std::string writeGlb(const Handle(TDocStd_Document) & doc, double linDeflection,
                     double angDeflection, const GltfWriteOptions& options, const char* op);

// For OCCT writers that only take a file name: runs `write` on a "mem://" URL
// ending in `extension`, which OCCT's file system keeps in memory, and returns
// the bytes written there.
std::string writeToMemory(const char* extension,
                          const std::function<void(const TCollection_AsciiString& url)>& write);

/// Mesh data returned from tessellation.
struct MeshData {
    float* positions = nullptr;
    float* normals = nullptr;
    float* uvs = nullptr;
    uint32_t* indices = nullptr;
    int32_t* faceGroups = nullptr;        // [triStart, triCount, faceHash] per face
    int32_t* faceGroupsIndexed = nullptr; // each face group's face, by position in the shape
    int positionCount = 0;
    int normalCount = 0;
    int uvCount = 0;
    int indexCount = 0;
    int faceGroupCount = 0;         // number of int32s (faceCount * 3)
    int faceGroupsIndexedCount = 0; // one per face group

    MeshData() = default;
    ~MeshData();
    MeshData(const MeshData& other);
    MeshData& operator=(const MeshData&) = delete;
    uint32_t getPositionsPtr() const;
    uint32_t getNormalsPtr() const;
    uint32_t getUvsPtr() const;
    uint32_t getIndicesPtr() const;
    uint32_t getFaceGroupsPtr() const;
    uint32_t getFaceGroupsIndexedPtr() const;
};

/// Bounding box result.
struct BBoxData {
    double xmin, ymin, zmin, xmax, ymax, zmax;
};

/// Edge line data for wireframe rendering.
struct EdgeData {
    float* points = nullptr;
    int32_t* edgeGroups = nullptr;        // [pointStart, pointCount, edgeHash] per edge
    int32_t* edgeGroupsIndexed = nullptr; // each edge group's edge, by position in the shape
    int pointCount = 0;
    int edgeGroupCount = 0;         // number of int32s (edgeCount * 3)
    int edgeGroupsIndexedCount = 0; // one per edge group

    EdgeData() = default;
    ~EdgeData();
    EdgeData(const EdgeData& other);
    EdgeData& operator=(const EdgeData&) = delete;
    uint32_t getPointsPtr() const;
    uint32_t getEdgeGroupsPtr() const;
    uint32_t getEdgeGroupsIndexedPtr() const;
};

/// Evolution data from an operation.
///
/// `modified`/`generated`/`deleted` cover the tracked input faces;
/// `edgeModified`/`edgeGenerated`/`edgeDeleted` cover every input edge (best effort).
/// `modified`/`generated`/`edgeModified`/`edgeGenerated` are run-length encoded as
/// `[inputHash, count, resultHash...]`; `deleted`/`edgeDeleted` are flat input hashes.
///
/// `firstShape`/`lastShape` are flat result hashes of the cap faces, filled by extrude,
/// revolve, pipe, sweep and loft. `spineGenerated`, filled by pipe and sweep, is
/// run-length encoded as `[spineEdgeHash, profileEdgeHash, count, faceHash...]`.
///
/// The `*Indexed` lists say the same by position instead of hash, so two sub-shapes
/// that share a hash stay apart. A position is 0-based, in `TopExp::MapShapes` order
/// for the sub-shape's kind within its shape. Inputs are numbered from 0 in the order
/// the operation reads them, and `inputShapes` holds `[hash, faceCount, edgeCount]`
/// for each. `resultCounts` is `[faceCount, edgeCount]` of the result.
/// `modifiedIndexed`/`generatedIndexed`/`edgeModifiedIndexed`/`edgeGeneratedIndexed`
/// are run-length encoded as `[input, position, count, kind, position...]`, `kind`
/// being the `TopAbs_ShapeEnum` value, and name only sub-shapes of the result.
/// `deletedIndexed`/`edgeDeletedIndexed` are `[input, position]` pairs.
/// `firstShapeIndexed`/`lastShapeIndexed` are result face positions, and
/// `spineGeneratedIndexed` is `[spineEdge, profileEdge, count, face...]`, the profile
/// being input 0.
struct EvolutionData {
    uint32_t resultId = 0;
    std::vector<int> modified;
    std::vector<int> generated;
    std::vector<int> deleted;
    std::vector<int> edgeModified;
    std::vector<int> edgeGenerated;
    std::vector<int> edgeDeleted;
    std::vector<int> firstShape;
    std::vector<int> lastShape;
    std::vector<int> spineGenerated;
    std::vector<int> inputShapes;
    std::vector<int> resultCounts;
    std::vector<int> modifiedIndexed;
    std::vector<int> generatedIndexed;
    std::vector<int> deletedIndexed;
    std::vector<int> edgeModifiedIndexed;
    std::vector<int> edgeGeneratedIndexed;
    std::vector<int> edgeDeletedIndexed;
    std::vector<int> firstShapeIndexed;
    std::vector<int> lastShapeIndexed;
    std::vector<int> spineGeneratedIndexed;
};

TopAbs_ShapeEnum parseShapeType(const std::string& name);

/// A shape's sub-shapes by kind, in `TopExp::MapShapes` order. Every position that the
/// facade reports uses this order. Each kind is mapped on first use.
class TopologyIndex {
  public:
    using Map = NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher>;

    /// Which of the shape's sub-shapes of one kind hold each of its sub-shapes of a
    /// lower kind, all by position: sub-shape `i`'s holders are `values[offsets[i]]`
    /// up to `values[offsets[i + 1]]`, each once and ascending. `offsets` has one
    /// entry more than there are sub-shapes.
    struct Ancestors {
        std::vector<int> offsets;
        std::vector<int> values;
    };

    explicit TopologyIndex(const TopoDS_Shape& shape) : shape_(shape) {}

    const Map& of(TopAbs_ShapeEnum kind);
    int count(TopAbs_ShapeEnum kind) {
        return of(kind).Extent();
    }
    /// `s`'s position among the shape's sub-shapes of its kind, or -1 where the shape
    /// does not hold it.
    int positionOf(const TopoDS_Shape& s);
    /// Cached for each pair. `ancestor` must be a kind that holds `sub`.
    const Ancestors& ancestors(TopAbs_ShapeEnum sub, TopAbs_ShapeEnum ancestor);

  private:
    TopoDS_Shape shape_;
    std::array<std::unique_ptr<Map>, TopAbs_SHAPE> maps_;
    std::map<int, std::unique_ptr<Ancestors>> ancestors_;
};

/// Projection result (hidden line removal).
struct ProjectionData {
    uint32_t visibleOutline = 0;
    uint32_t visibleSmooth = 0;
    uint32_t visibleSharp = 0;
    uint32_t hiddenOutline = 0;
    uint32_t hiddenSmooth = 0;
    uint32_t hiddenSharp = 0;
};

/// NURBS/BSpline curve data extracted from an edge.
struct NurbsCurveData {
    int degree = 0;
    bool rational = false;
    bool periodic = false;
    std::vector<double> knots;
    std::vector<int> multiplicities;
    std::vector<double> poles; // flat [x,y,z, x,y,z, ...]
    std::vector<double> weights;
};

/// A B-spline surface: the layout `nurbsSurface` takes, so a reader's result rebuilds it.
struct NurbsSurfaceData {
    int degreeU = 0;
    int degreeV = 0;
    int nbPolesU = 0;
    int nbPolesV = 0;
    bool periodicU = false;
    bool periodicV = false;
    std::vector<double> knotsU;
    std::vector<double> knotsV;
    std::vector<int> multiplicitiesU;
    std::vector<int> multiplicitiesV;
    std::vector<double> poles;   // flat xyz, pole (i, j) at index i * nbPolesV + j
    std::vector<double> weights; // same order, empty unless rational
};

/// Exact parameters of an edge's curve, with the shape's location applied.
///
/// `kind` is `curveType`'s name for the curve. `params` by kind, where a frame is
/// [location xyz, axis xyz, x direction xyz]:
///   line       [point xyz, direction xyz]
///   circle     [frame, radius]
///   ellipse    [frame, major radius, minor radius] (x direction is the major axis)
///   hyperbola  [frame, major radius, minor radius]
///   parabola   [frame, focal length]
/// Other kinds have empty `params`. `bspline` is set when `hasBSpline`: always for
/// "bspline", and for other kinds without params when OCCT can convert the curve. It
/// holds the whole curve for "bspline" and "bezier", and the edge's range otherwise.
struct CurveData {
    std::string kind;
    double first = 0.0;
    double last = 0.0;
    std::vector<double> params;
    bool hasBSpline = false;
    NurbsCurveData bspline;
};

/// Exact parameters of a face's surface, with the shape's location applied.
///
/// `kind` is `surfaceType`'s name for the surface. `params` by kind, where a frame is
/// [location xyz, axis xyz, x direction xyz] and `isDirect` is its handedness:
///   plane     [frame] (axis is the plane's normal, ignoring the face's orientation)
///   cylinder  [frame, radius]
///   cone      [frame, reference radius, semi-angle]
///   sphere    [frame, radius]
///   torus     [frame, major radius, minor radius]
/// Other kinds have empty `params`. `bspline` is set when `hasBSpline`: always for
/// "bspline", and for other kinds when OCCT can convert the surface. It holds the whole
/// surface for "bspline" and "bezier", and the face's UV bounds otherwise.
struct SurfaceData {
    std::string kind;
    bool isDirect = true;
    std::vector<double> params;
    bool hasBSpline = false;
    NurbsSurfaceData bspline;
};

/// Batch mesh data: concatenated positions/normals/indices with per-shape offsets.
struct MeshBatchData {
    float* positions = nullptr;
    float* normals = nullptr;
    uint32_t* indices = nullptr;
    int32_t* shapeOffsets = nullptr; // [posStart, posCount, idxStart, idxCount] per shape
    int positionCount = 0;
    int normalCount = 0;
    int indexCount = 0;
    int shapeCount = 0; // number of shapes (shapeOffsets has shapeCount * 4 int32s)

    MeshBatchData() = default;
    ~MeshBatchData();
    MeshBatchData(const MeshBatchData& other);
    MeshBatchData& operator=(const MeshBatchData&) = delete;
    uint32_t getPositionsPtr() const;
    uint32_t getNormalsPtr() const;
    uint32_t getIndicesPtr() const;
    uint32_t getShapeOffsetsPtr() const;
};

/// XCAF label info returned from queries.
struct XCAFLabelInfo {
    int labelId = 0;
    std::string name;
    bool hasColor = false;
    double r = 0, g = 0, b = 0;
    bool isAssembly = false;
    bool isComponent = false;
    uint32_t shapeId = 0;
};

/// Arena-based OCCT kernel — full brepjs KernelAdapter coverage.
class OcctKernel {
  public:
    OcctKernel();
    ~OcctKernel();

    // --- Arena management ---
    void release(uint32_t id);
    void releaseAll();
    uint32_t getShapeCount();
    uint32_t topologyIndexCount();
    uint32_t checkpoint();
    void releaseSince(uint32_t mark);

    // --- Primitives ---
    uint32_t makeBox(double dx, double dy, double dz);
    uint32_t makeBoxFromCorners(double x1, double y1, double z1, double x2, double y2, double z2);
    uint32_t makeCylinder(double radius, double height);
    uint32_t makeSphere(double radius);
    uint32_t makeCone(double r1, double r2, double height);
    uint32_t makeTorus(double majorRadius, double minorRadius);
    uint32_t halfSpace(double ox, double oy, double oz, double nx, double ny, double nz);
    uint32_t makeEllipsoid(double rx, double ry, double rz);
    uint32_t makeRectangle(double width, double height);

    // --- Booleans ---
    uint32_t fuse(uint32_t a, uint32_t b);
    uint32_t cut(uint32_t a, uint32_t b);
    uint32_t common(uint32_t a, uint32_t b);
    uint32_t intersect(uint32_t a, uint32_t b);
    uint32_t section(uint32_t a, uint32_t b);
    uint32_t sectionPlane(uint32_t shapeId, double ox, double oy, double oz, double nx, double ny,
                          double nz);
    uint32_t fuseAll(std::vector<uint32_t> shapeIds);
    uint32_t cutAll(uint32_t shapeId, std::vector<uint32_t> toolIds);
    EvolutionData booleanOp(int opCode, std::vector<uint32_t> argIds, std::vector<uint32_t> toolIds,
                            int glue, double fuzzyValue, double simplifyAngularTolerance,
                            std::vector<int> inputFaceHashes, int hashUpperBound);
    uint32_t split(uint32_t shapeId, std::vector<uint32_t> toolIds);
    uint32_t splitWithOptions(uint32_t shapeId, std::vector<uint32_t> toolIds, double fuzzyValue,
                              int glue, bool nonDestructive, bool checkInverted);
    uint32_t intersectionCells(std::vector<uint32_t> shapeIds);

    // --- Modeling operations ---
    uint32_t extrude(uint32_t shapeId, double dx, double dy, double dz);
    uint32_t revolve(uint32_t shapeId, double px, double py, double pz, double dx, double dy,
                     double dz, double angleRad);
    uint32_t fillet(uint32_t solidId, std::vector<uint32_t> edgeIds, double radius);
    uint32_t chamfer(uint32_t solidId, std::vector<uint32_t> edgeIds, double distance);
    uint32_t chamferDistAngle(uint32_t solidId, std::vector<uint32_t> edgeIds, double distance,
                              double angleDeg);
    uint32_t chamferAsymmetric(uint32_t solidId, uint32_t edgeId, double distance1,
                               double distance2, uint32_t referenceFaceId);
    uint32_t filletRadii(uint32_t solidId, std::vector<uint32_t> edgeIds,
                         std::vector<double> startRadii, std::vector<double> endRadii);
    uint32_t chamferDistances(uint32_t solidId, std::vector<uint32_t> edgeIds,
                              std::vector<double> distances1, std::vector<double> distances2,
                              std::vector<uint32_t> referenceFaceIds);
    uint32_t chamferDistAngles(uint32_t solidId, std::vector<uint32_t> edgeIds,
                               std::vector<double> distances, std::vector<double> anglesDeg,
                               std::vector<uint32_t> referenceFaceIds);
    uint32_t shell(uint32_t solidId, std::vector<uint32_t> faceIds, double thickness,
                   double tolerance);
    uint32_t offset(uint32_t solidId, double distance, double tolerance);
    uint32_t shellWithJoin(uint32_t solidId, std::vector<uint32_t> faceIds, double thickness,
                           double tolerance, int joinType);
    uint32_t offsetWithJoin(uint32_t solidId, double distance, double tolerance, int joinType);
    uint32_t offsetFaces(uint32_t solidId, std::vector<uint32_t> faceIds,
                         std::vector<double> distances, double others, double tolerance);
    uint32_t stretch(uint32_t shapeId, double ox, double oy, double oz, double nx, double ny,
                     double nz, double distance);
    uint32_t stretchFace(uint32_t shapeId, uint32_t faceId, double distance);
    uint32_t draft(uint32_t shapeId, uint32_t faceId, double angleRad, double dx, double dy,
                   double dz);
    uint32_t draftFaces(uint32_t shapeId, std::vector<uint32_t> faceIds,
                        std::vector<double> anglesRad, double dx, double dy, double dz, double px,
                        double py, double pz, double nx, double ny, double nz);

    // --- Sweep operations ---
    uint32_t pipe(uint32_t profileId, uint32_t spineId);
    uint32_t simplePipe(uint32_t profileId, uint32_t spineId);
    uint32_t loft(std::vector<uint32_t> wireIds, bool isSolid, bool ruled);
    uint32_t loftWithVertices(std::vector<uint32_t> wireIds, bool isSolid, bool ruled,
                              uint32_t startVertexId, uint32_t endVertexId);
    uint32_t filletConcave(uint32_t solidId, std::vector<uint32_t> edgeIds, double radius);
    uint32_t sweep(uint32_t wireId, uint32_t spineId, int transitionMode);
    uint32_t sweepPipeShell(uint32_t profileId, uint32_t spineId, bool freenet, bool smooth);
    uint32_t sweepOriented(uint32_t profileId, uint32_t spineId, int mode, double upX, double upY,
                           double upZ, uint32_t auxSpineId, bool curvilinearEquivalence,
                           int contactMode, double tol3d, double boundTol, double tolAngular);
    uint32_t sweepAdvanced(uint32_t profileId, uint32_t spineId, int mode, double upX, double upY,
                           double upZ, uint32_t auxSpineId, bool curvilinearEquivalence,
                           int guideContact, int transitionMode, bool withContact,
                           bool withCorrection, double tol3d, double boundTol, double tolAngular);
    uint32_t sweepFull(uint32_t profileId, uint32_t spineId, int mode, double upX, double upY,
                       double upZ, uint32_t auxSpineId, bool curvilinearEquivalence,
                       int guideContact, int transitionMode, bool withContact, bool withCorrection,
                       double tol3d, double boundTol, double tolAngular, uint32_t supportId,
                       int maxDegree, int maxSegments, int lawKind, double lawLength,
                       double lawEndFactor);
    uint32_t draftPrism(uint32_t shapeId, double dx, double dy, double dz, double angleDeg);
    uint32_t revolveVec(uint32_t shapeId, double cx, double cy, double cz, double dx, double dy,
                        double dz, double angle);

    // --- Shape construction ---
    uint32_t makeVertex(double x, double y, double z);
    uint32_t makeEdge(uint32_t v1, uint32_t v2);
    uint32_t makeLineEdge(double x1, double y1, double z1, double x2, double y2, double z2);
    uint32_t makeCircleEdge(double cx, double cy, double cz, double nx, double ny, double nz,
                            double radius);
    uint32_t makeCircleEdgeOriented(double cx, double cy, double cz, double nx, double ny,
                                    double nz, double xx, double xy, double xz, double radius);
    uint32_t makeCircleArc(double cx, double cy, double cz, double nx, double ny, double nz,
                           double radius, double startAngle, double endAngle);
    uint32_t makeArcEdge(double x1, double y1, double z1, double x2, double y2, double z2,
                         double x3, double y3, double z3);
    uint32_t makeEllipseEdge(double cx, double cy, double cz, double nx, double ny, double nz,
                             double majorRadius, double minorRadius);
    uint32_t makeEllipseArc(double cx, double cy, double cz, double nx, double ny, double nz,
                            double majorRadius, double minorRadius, double startAngle,
                            double endAngle);
    uint32_t makeEllipseArcOriented(double cx, double cy, double cz, double nx, double ny,
                                    double nz, double xx, double xy, double xz, double majorRadius,
                                    double minorRadius, double startAngle, double endAngle);
    uint32_t makeHyperbolaArc(double cx, double cy, double cz, double nx, double ny, double nz,
                              double majorRadius, double minorRadius, double startParam,
                              double endParam);
    uint32_t makeHyperbolaArcOriented(double cx, double cy, double cz, double nx, double ny,
                                      double nz, double xx, double xy, double xz,
                                      double majorRadius, double minorRadius, double startParam,
                                      double endParam);
    uint32_t makeParabolaArc(double vx, double vy, double vz, double nx, double ny, double nz,
                             double focal, double startParam, double endParam);
    uint32_t makeParabolaArcOriented(double vx, double vy, double vz, double nx, double ny,
                                     double nz, double xx, double xy, double xz, double focal,
                                     double startParam, double endParam);
    uint32_t makeBezierEdge(std::vector<double> flatPoints);
    uint32_t makeBSplineEdge(std::vector<double> poles, std::vector<double> weights,
                             std::vector<double> knots, std::vector<int> multiplicities, int degree,
                             bool periodic);
    uint32_t makeTangentArc(double x1, double y1, double z1, double tx, double ty, double tz,
                            double x2, double y2, double z2);
    uint32_t makeHelixWire(double px, double py, double pz, double dx, double dy, double dz,
                           double pitch, double height, double radius);
    uint32_t makeHelixWireHanded(double px, double py, double pz, double dx, double dy, double dz,
                                 double pitch, double height, double radius, bool leftHanded);
    uint32_t threadGroove(double px, double py, double pz, double dx, double dy, double dz,
                          double pitch, double length, double coverRadius, double rootRadius,
                          double coverHalfWidth, double rootHalfWidth, double phase);
    uint32_t threadGrooveWithTolerance(double px, double py, double pz, double dx, double dy,
                                       double dz, double pitch, double length, double coverRadius,
                                       double rootRadius, double coverHalfWidth,
                                       double rootHalfWidth, double phase, double tolerance);
    uint32_t makeWire(std::vector<uint32_t> edgeIds);
    uint32_t makeFace(uint32_t wireId);
    uint32_t makeNonPlanarFace(uint32_t wireId);
    uint32_t fillSurface(std::vector<uint32_t> freeEdgeIds, std::vector<uint32_t> supportedEdgeIds,
                         std::vector<uint32_t> supportFaceIds, std::vector<int> supportOrders,
                         std::vector<uint32_t> guideEdgeIds, std::vector<double> flatPoints,
                         uint32_t initFaceId, std::vector<double> params);
    uint32_t edgeOnSurface(uint32_t faceId, std::vector<double> flatPoints, double tolerance,
                           bool closed);
    uint32_t interpolateUVCurveOnSurface(uint32_t faceId, std::vector<double> uvFlat,
                                         std::vector<double> paramsFlat, bool periodic,
                                         double tolerance);
    uint32_t addHolesInFace(uint32_t faceId, std::vector<uint32_t> holeWireIds);
    uint32_t removeHolesFromFace(uint32_t faceId, std::vector<int> holeIndices);
    uint32_t solidFromShell(uint32_t shellId);
    uint32_t makeSolid(uint32_t shellId);
    uint32_t sew(std::vector<uint32_t> shapeIds, double tolerance);
    uint32_t sewAndSolidify(std::vector<uint32_t> faceIds, double tolerance);
    uint32_t buildSolidFromFaces(std::vector<uint32_t> faceIds, double tolerance);
    uint32_t makeCompound(std::vector<uint32_t> shapeIds);
    uint32_t buildTriFace(double ax, double ay, double az, double bx, double by, double bz,
                          double cx2, double cy2, double cz2);

    // --- Transforms ---
    uint32_t translate(uint32_t id, double dx, double dy, double dz);
    uint32_t rotate(uint32_t id, double px, double py, double pz, double dx, double dy, double dz,
                    double angleRad);
    uint32_t scale(uint32_t id, double px, double py, double pz, double factor);
    uint32_t mirror(uint32_t id, double px, double py, double pz, double nx, double ny, double nz);
    uint32_t copy(uint32_t id);
    uint32_t transform(uint32_t id, std::vector<double> matrix);
    uint32_t located(uint32_t id, std::vector<double> matrix);
    uint32_t generalTransform(uint32_t id, std::vector<double> matrix);
    uint32_t linearPattern(uint32_t id, double dx, double dy, double dz, double spacing, int count);
    uint32_t circularPattern(uint32_t id, double cx, double cy, double cz, double ax, double ay,
                             double az, double angle, int count);
    std::vector<double> composeTransform(std::vector<double> m1, std::vector<double> m2);

    // --- Batch operations ---
    std::vector<uint32_t> translateBatch(std::vector<uint32_t> ids, std::vector<double> offsets);
    uint32_t booleanPipeline(uint32_t baseId, std::vector<int> opCodes,
                             std::vector<uint32_t> toolIds);
    std::vector<double> queryBatch(std::vector<uint32_t> ids);
    std::vector<uint32_t> filletBatch(std::vector<uint32_t> solidIds, std::vector<int> edgeCounts,
                                      std::vector<uint32_t> flatEdgeIds, std::vector<double> radii);
    std::vector<uint32_t> transformBatch(std::vector<uint32_t> ids, std::vector<double> matrices);
    std::vector<uint32_t> rotateBatch(std::vector<uint32_t> ids, std::vector<double> params);
    std::vector<uint32_t> scaleBatch(std::vector<uint32_t> ids, std::vector<double> params);
    std::vector<uint32_t> mirrorBatch(std::vector<uint32_t> ids, std::vector<double> params);

    // --- Topology query ---
    std::string getShapeType(uint32_t id);
    std::vector<uint32_t> getSubShapes(uint32_t id, const std::string& shapeType);
    int subShapeCount(uint32_t id, const std::string& shapeType);
    std::vector<int> subShapeHashes(uint32_t id, const std::string& shapeType, int hashUpperBound);
    uint32_t downcast(uint32_t id, const std::string& targetType);
    double distanceBetween(uint32_t a, uint32_t b);
    std::vector<double> closestPoints(uint32_t a, uint32_t b);
    bool isSame(uint32_t a, uint32_t b);
    bool isEqual(uint32_t a, uint32_t b);
    bool isNull(uint32_t id);
    int hashCode(uint32_t id, int upperBound);
    std::string shapeOrientation(uint32_t id);
    std::vector<uint32_t> sharedEdges(uint32_t faceA, uint32_t faceB);
    std::vector<uint32_t> adjacentFaces(uint32_t shapeId, uint32_t faceId);
    std::vector<uint32_t> iterShapes(uint32_t id);
    std::vector<uint32_t> wireEdgesOnFace(uint32_t wireId, uint32_t faceId);
    std::vector<int> edgeToFaceMap(uint32_t id, int hashUpperBound);
    std::vector<int> subShapesIndexed(uint32_t shapeId, uint32_t partId,
                                      const std::string& shapeType);
    std::vector<int> ancestorsIndexed(uint32_t id, const std::string& subType,
                                      const std::string& ancestorType);

    // --- Tessellation / Mesh ---
    MeshData tessellate(uint32_t id, double linearDeflection, double angularDeflection);
    MeshData tessellateRelative(uint32_t id, double linearDeflection, double angularDeflection);
    EdgeData wireframe(uint32_t id, double deflection, int source);
    bool hasTriangulation(uint32_t id);
    MeshData meshShape(uint32_t id, double linearDeflection, double angularDeflection);
    MeshBatchData meshBatch(std::vector<uint32_t> ids, double linearDeflection,
                            double angularDeflection);

    // --- I/O ---
    uint32_t importStep(const std::string& data);
    std::string exportStep(uint32_t id);
    std::string exportStepWithUnit(uint32_t id, const std::string& unit);
    std::string exportStepWithOptions(uint32_t id, const std::string& unit,
                                      const std::string& schema);
    uint32_t importStl(const std::string& data);
    std::string exportStl(uint32_t id, double linearDeflection, bool ascii);
    std::string exportStlBinary(uint32_t id, double linearDeflection);
    uint32_t importStlBinary(const std::string& data);
    std::string toBREP(uint32_t id);
    uint32_t fromBREP(const std::string& data);
    std::string exportBrepBinary(uint32_t id);
    uint32_t importBrepBinary(const std::string& path);
    std::string toBREPBinary(uint32_t id);
    uint32_t fromBREPBinary(const std::string& data);

    // --- Query / Measure ---
    BBoxData getBoundingBox(uint32_t id, bool useTriangulation);
    BBoxData getBoundingBoxLoose(uint32_t id, bool useTriangulation);
    double getVolume(uint32_t id);
    double getSurfaceArea(uint32_t id);
    double getLength(uint32_t id);
    double shapeTolerance(uint32_t id);
    std::vector<double> getCenterOfMass(uint32_t id);
    bool degeneratedShape(uint32_t id);
    std::vector<double> getSurfaceCenterOfMass(uint32_t faceId);
    std::vector<double> getLinearCenterOfMass(uint32_t id);
    std::vector<double> surfaceCurvature(uint32_t faceId, double u, double v);
    std::vector<double> getInertia(uint32_t id);
    bool containsPoint(uint32_t id, double x, double y, double z, double tolerance);
    std::vector<double> castRays(uint32_t id, std::vector<double> rays, double tolerance);

    // --- Vertex/Surface query ---
    std::vector<double> vertexPosition(uint32_t vertexId);
    std::string surfaceType(uint32_t faceId);
    SurfaceData surfaceData(uint32_t faceId);
    std::vector<double> surfaceNormal(uint32_t faceId, double u, double v);
    std::vector<double> pointOnSurface(uint32_t faceId, double u, double v);
    uint32_t outerWire(uint32_t faceId);
    uint32_t reverseSurfaceU(uint32_t faceId);
    std::vector<double> uvBounds(uint32_t faceId);
    std::vector<double> uvFromPoint(uint32_t faceId, double x, double y, double z);
    std::vector<double> getFaceCylinderData(uint32_t faceId);
    std::vector<double> projectPointOnFace(uint32_t faceId, double x, double y, double z);
    std::string classifyPointOnFace(uint32_t faceId, double u, double v);
    std::string classifyPointOnFaceWithTolerance(uint32_t faceId, double u, double v,
                                                 double tolerance);
    std::string classifyPoint(uint32_t id, double x, double y, double z, double tolerance);

    // --- Curve ops ---
    std::string curveType(uint32_t edgeId);
    CurveData curveData(uint32_t edgeId);
    CurveData curveOnSurfaceData(uint32_t edgeId, uint32_t faceId);
    std::vector<double> curvePointAtParam(uint32_t edgeId, double param);
    std::vector<double> curveTangent(uint32_t edgeId, double param);
    std::vector<double> curveParameters(uint32_t edgeId);
    bool curveIsClosed(uint32_t edgeId);
    bool curveIsPeriodic(uint32_t edgeId);
    double curveLength(uint32_t edgeId);
    uint32_t interpolatePoints(std::vector<double> flatPoints, bool periodic);
    uint32_t interpolatePointsWithTangents(std::vector<double> flatPoints, double startTanX,
                                           double startTanY, double startTanZ, double endTanX,
                                           double endTanY, double endTanZ);
    std::vector<double> projectPointOnEdge(uint32_t edgeId, double x, double y, double z);
    uint32_t approximatePoints(std::vector<double> flatPoints, double tolerance);
    uint32_t approximatePointsWithOptions(std::vector<double> flatPoints, double tolerance,
                                          int minDegree, int maxDegree,
                                          std::vector<double> smoothingWeights);

    // --- Modifier (expanded) ---
    uint32_t thicken(uint32_t shapeId, double thickness, double tolerance);
    uint32_t defeature(uint32_t shapeId, std::vector<uint32_t> faceIds, double tolerance);
    uint32_t reverseShape(uint32_t id);
    uint32_t simplify(uint32_t id);
    uint32_t filletVariable(uint32_t solidId, uint32_t edgeId, double startRadius,
                            double endRadius);
    uint32_t offsetWire2D(uint32_t wireId, double offset, int joinType);

    // --- Evolution (operations with shape history) ---
    EvolutionData extrudeWithHistory(uint32_t shapeId, double dx, double dy, double dz,
                                     std::vector<int> inputFaceHashes, int hashUpperBound);
    EvolutionData revolveWithHistory(uint32_t shapeId, double px, double py, double pz, double dx,
                                     double dy, double dz, double angleRad,
                                     std::vector<int> inputFaceHashes, int hashUpperBound);
    EvolutionData pipeWithHistory(uint32_t profileId, uint32_t spineId,
                                  std::vector<int> inputFaceHashes, int hashUpperBound);
    /// `auxSpineId` and `supportId` may be 0. `options` is empty for the defaults, or
    /// [mode, upX, upY, upZ, curvilinearEquivalence, guideContact, transitionMode,
    /// withContact, withCorrection, tol3d, boundTol, tolAngular, maxDegree, maxSegments,
    /// lawKind, lawLength, lawEndFactor], each as `sweepFull` takes it.
    EvolutionData sweepWithHistory(uint32_t profileId, uint32_t spineId, uint32_t auxSpineId,
                                   uint32_t supportId, std::vector<double> options,
                                   std::vector<int> inputFaceHashes, int hashUpperBound);
    /// `startVertexId` and `endVertexId` may be 0.
    EvolutionData loftWithHistory(std::vector<uint32_t> wireIds, bool isSolid, bool ruled,
                                  uint32_t startVertexId, uint32_t endVertexId,
                                  std::vector<int> inputFaceHashes, int hashUpperBound);
    EvolutionData unifySameDomainWithHistory(uint32_t id, std::vector<int> inputFaceHashes,
                                             int hashUpperBound);
    EvolutionData transformWithHistory(uint32_t id, std::vector<double> matrix,
                                       std::vector<int> inputFaceHashes, int hashUpperBound);
    EvolutionData translateWithHistory(uint32_t id, double dx, double dy, double dz,
                                       std::vector<int> inputFaceHashes, int hashUpperBound);
    EvolutionData fuseWithHistory(uint32_t a, uint32_t b, std::vector<int> inputFaceHashes,
                                  int hashUpperBound);
    EvolutionData cutWithHistory(uint32_t a, uint32_t b, std::vector<int> inputFaceHashes,
                                 int hashUpperBound);
    EvolutionData filletWithHistory(uint32_t solidId, std::vector<uint32_t> edgeIds, double radius,
                                    std::vector<int> inputFaceHashes, int hashUpperBound);
    EvolutionData rotateWithHistory(uint32_t id, double px, double py, double pz, double dx,
                                    double dy, double dz, double angle,
                                    std::vector<int> inputFaceHashes, int hashUpperBound);
    EvolutionData mirrorWithHistory(uint32_t id, double px, double py, double pz, double nx,
                                    double ny, double nz, std::vector<int> inputFaceHashes,
                                    int hashUpperBound);
    EvolutionData scaleWithHistory(uint32_t id, double cx, double cy, double cz, double factor,
                                   std::vector<int> inputFaceHashes, int hashUpperBound);
    EvolutionData intersectWithHistory(uint32_t a, uint32_t b, std::vector<int> inputFaceHashes,
                                       int hashUpperBound);
    EvolutionData chamferWithHistory(uint32_t solidId, std::vector<uint32_t> edgeIds,
                                     double distance, std::vector<int> inputFaceHashes,
                                     int hashUpperBound);
    EvolutionData filletRadiiWithHistory(uint32_t solidId, std::vector<uint32_t> edgeIds,
                                         std::vector<double> startRadii,
                                         std::vector<double> endRadii,
                                         std::vector<int> inputFaceHashes, int hashUpperBound);
    EvolutionData chamferDistancesWithHistory(uint32_t solidId, std::vector<uint32_t> edgeIds,
                                              std::vector<double> distances1,
                                              std::vector<double> distances2,
                                              std::vector<uint32_t> referenceFaceIds,
                                              std::vector<int> inputFaceHashes, int hashUpperBound);
    EvolutionData chamferDistAnglesWithHistory(uint32_t solidId, std::vector<uint32_t> edgeIds,
                                               std::vector<double> distances,
                                               std::vector<double> anglesDeg,
                                               std::vector<uint32_t> referenceFaceIds,
                                               std::vector<int> inputFaceHashes,
                                               int hashUpperBound);
    EvolutionData draftFacesWithHistory(uint32_t shapeId, std::vector<uint32_t> faceIds,
                                        std::vector<double> anglesRad, double dx, double dy,
                                        double dz, double px, double py, double pz, double nx,
                                        double ny, double nz, std::vector<int> inputFaceHashes,
                                        int hashUpperBound);
    EvolutionData shellWithHistory(uint32_t solidId, std::vector<uint32_t> faceIds,
                                   double thickness, double tolerance,
                                   std::vector<int> inputFaceHashes, int hashUpperBound);
    EvolutionData offsetWithHistory(uint32_t solidId, double distance, double tolerance,
                                    std::vector<int> inputFaceHashes, int hashUpperBound);
    EvolutionData shellWithHistoryAndJoin(uint32_t solidId, std::vector<uint32_t> faceIds,
                                          double thickness, double tolerance,
                                          std::vector<int> inputFaceHashes, int hashUpperBound,
                                          int joinType);
    EvolutionData offsetWithHistoryAndJoin(uint32_t solidId, double distance, double tolerance,
                                           std::vector<int> inputFaceHashes, int hashUpperBound,
                                           int joinType);
    EvolutionData offsetFacesWithHistory(uint32_t solidId, std::vector<uint32_t> faceIds,
                                         std::vector<double> distances, double others,
                                         double tolerance, std::vector<int> inputFaceHashes,
                                         int hashUpperBound);
    EvolutionData stretchWithHistory(uint32_t shapeId, double ox, double oy, double oz, double nx,
                                     double ny, double nz, double distance,
                                     std::vector<int> inputFaceHashes, int hashUpperBound);
    EvolutionData stretchFaceWithHistory(uint32_t shapeId, uint32_t faceId, double distance,
                                         std::vector<int> inputFaceHashes, int hashUpperBound);
    EvolutionData thickenWithHistory(uint32_t shapeId, double thickness, double tolerance,
                                     std::vector<int> inputFaceHashes, int hashUpperBound);

    // --- Projection (HLR) ---
    ProjectionData projectEdges(uint32_t shapeId, double ox, double oy, double oz, double dx,
                                double dy, double dz, double xx, double xy, double xz,
                                bool hasXAxis);

    // --- NURBS introspection ---
    NurbsCurveData getNurbsCurveData(uint32_t edgeId);
    uint32_t curveDegreeElevate(uint32_t edgeId, int elevateBy);
    uint32_t curveKnotInsert(uint32_t edgeId, double knot, int times);
    uint32_t curveKnotRemove(uint32_t edgeId, double knot, double tolerance);
    uint32_t curveKnotSetMultiplicity(uint32_t edgeId, int knotIndex, int multiplicity);
    uint32_t curveDegreeReduce(uint32_t edgeId, int targetDegree, double tolerance);
    std::vector<uint32_t> curveSplit(uint32_t edgeId, double param);

    // --- Surface construction ---
    uint32_t bsplineSurface(std::vector<double> flatPoints, int rows, int cols);
    uint32_t nurbsSurface(std::vector<double> flatPoles, std::vector<double> weights,
                          std::vector<double> knotsU, std::vector<double> knotsV,
                          std::vector<int> multsU, std::vector<int> multsV,
                          std::vector<int> layout);

    // --- 2D→3D curve lifting ---
    uint32_t liftCurve2dToPlane(std::vector<double> flatPoints2d, double planeOx, double planeOy,
                                double planeOz, double planeZx, double planeZy, double planeZz,
                                double planeXx, double planeXy, double planeXz);

    // --- XCAF (assembly/color/glTF support) ---
    uint32_t xcafNewDocument();
    void xcafClose(uint32_t docId);
    int xcafAddShape(uint32_t docId, uint32_t shapeId);
    int xcafAddAssembly(uint32_t docId, uint32_t shapeId);
    void xcafSetLengthUnit(uint32_t docId, const std::string& unit);
    int xcafAddReference(uint32_t docId, int parentLabelId, int prototypeLabelId, double m00,
                         double m01, double m02, double m03, double m10, double m11, double m12,
                         double m13, double m20, double m21, double m22, double m23);
    int xcafAddComponent(uint32_t docId, int parentLabelId, uint32_t shapeId, double tx, double ty,
                         double tz, double rx, double ry, double rz);
    void xcafSetColor(uint32_t docId, int labelId, double r, double g, double b);
    void xcafSetName(uint32_t docId, int labelId, const std::string& name);
    XCAFLabelInfo xcafGetLabelInfo(uint32_t docId, int labelId);
    std::vector<int> xcafGetChildLabels(uint32_t docId, int parentLabelId);
    std::vector<int> xcafGetRootLabels(uint32_t docId);
    int xcafGetReferredLabel(uint32_t docId, int labelId);
    std::vector<double> xcafGetLabelLocation(uint32_t docId, int labelId);
    std::vector<int> xcafGetSubShapeLabels(uint32_t docId, int labelId);
    int xcafAddSubShape(uint32_t docId, int labelId, uint32_t shapeId);
    std::string xcafExportSTEP(uint32_t docId);
    std::string xcafExportSTEPWithUnit(uint32_t docId, const std::string& unit);
    std::string xcafExportSTEPWithOptions(uint32_t docId, const std::string& unit,
                                          const std::string& schema);
    uint32_t xcafImportSTEP(const std::string& stepData);
    std::string xcafExportGLTF(uint32_t docId, double linDeflection, double angDeflection);
    std::string xcafExportGLB(uint32_t docId, double linDeflection, double angDeflection);
    std::string xcafExportGLBWithOptions(uint32_t docId, double linDeflection, double angDeflection,
                                         const std::string& unit, const std::string& nodeNameFormat,
                                         const std::string& meshNameFormat, bool forceUVExport);

    // --- Surface-based edge/face ---
    uint32_t makeFaceOnSurface(uint32_t faceId, uint32_t wireId);

    // --- Extrusion law ---
    uint32_t buildExtrusionLaw(const std::string& profile, double length, double endFactor);
    uint32_t trimLaw(uint32_t lawId, double first, double last);
    uint32_t sweepWithLaw(uint32_t profileId, uint32_t spineId, uint32_t lawId);

    // --- Wire/curve repair ---
    void buildCurves3d(uint32_t wireId);
    uint32_t fixWireOnFace(uint32_t wireId, uint32_t faceId, double tolerance);

    // --- Null shape (for test support) ---
    uint32_t makeNullShape();

    // --- Healing / Repair ---
    uint32_t fixShape(uint32_t id);
    uint32_t unifySameDomain(uint32_t id);
    uint32_t unifySameDomainWithin(uint32_t id, double linearTolerance, double angularTolerance);
    bool isValid(uint32_t id);
    uint32_t healSolid(uint32_t id, double tolerance);
    uint32_t healFace(uint32_t id, double tolerance);
    uint32_t healWire(uint32_t id, double tolerance);
    uint32_t fixFaceOrientations(uint32_t id);
    uint32_t removeDegenerateEdges(uint32_t id);

    // --- Bulk array marshalling (Embind heap transfer) ---
    // Lets the JS wrapper hand large arrays to the kernel in one HEAP copy
    // instead of N per-element push_back() boundary crossings.
    // Addresses cross as uint32_t: the heap may grow past 2 GB, where an int
    // address would reach JavaScript as a negative number.
    uint32_t allocBytes(int byteCount);
    void freeBytes(uint32_t ptr);
    std::vector<double> vectorF64FromHeap(uint32_t ptr, int count);
    std::vector<uint32_t> vectorU32FromHeap(uint32_t ptr, int count);
    std::vector<int> vectorI32FromHeap(uint32_t ptr, int count);

  private:
    /// Collects shapes a multi-result method stores before it returns.
    ///
    /// Until the method returns, those IDs exist only inside the facade: a throw
    /// partway through leaves the caller no handle to release them with, so they
    /// would sit in the arena until releaseAll. Shapes added here are released
    /// on unwind unless take() hands them to the caller.
    class BatchScope {
      public:
        BatchScope(OcctKernel& kernel, size_t expected);
        ~BatchScope();
        BatchScope(const BatchScope&) = delete;
        BatchScope& operator=(const BatchScope&) = delete;

        uint32_t add(const TopoDS_Shape& shape);
        std::vector<uint32_t> take();

      private:
        OcctKernel& kernel_;
        std::vector<uint32_t> ids_;
    };

    uint32_t store(const TopoDS_Shape& shape);
    const TopoDS_Shape& get(uint32_t id) const;
    /// The stored shape's topology index, kept in its arena entry from now until the
    /// shape is released. Only a call that answers by position asks for this.
    TopologyIndex& keptTopology(uint32_t id);
    /// The index that the entry keeps, if there is one. If not, `scratch`, which must
    /// index the same shape.
    TopologyIndex& topologyFor(uint32_t id, TopologyIndex& scratch);
    TopoDS_Shape normalizeSolidOrientation(const TopoDS_Shape& shape);
    MeshData buildMeshData(uint32_t id, double linearDeflection, double angularDeflection,
                           bool relative);

    /// A stored shape never changes, so its index stays correct. The erase of the entry
    /// frees both.
    struct ArenaEntry {
        TopoDS_Shape shape;
        std::unique_ptr<TopologyIndex> topology;
    };
    std::unordered_map<uint32_t, ArenaEntry> arena_;
    uint32_t nextId_ = 1;

    // XCAF document storage
    struct XCAFDocRecord {
        Handle(TDocStd_Document) doc;
        std::map<int, TDF_Label> labelRegistry;
        std::unordered_map<TDF_Label, int> labelIds;
        int nextLabelId = 1;
        std::unordered_set<TDF_Label> staleAssemblies;
        // The compounds that addChild placed as their member: see xcafStandIn.
        NCollection_IndexedMap<TopoDS_Shape, TopTools_ShapeMapHasher> soleWrappers;
        // The unit a STEP export writes when the caller names none.
        UnitsMethods_LengthUnit lengthUnit = UnitsMethods_LengthUnit_Millimeter;
    };
    // One facade ID per TDF_Label for the document's lifetime, so repeated
    // traversals hand back the same tags instead of growing the registry.
    static int registerLabel(XCAFDocRecord& record, const TDF_Label& label);
    // Turns a part into an assembly whose first component, at identity, is the geometry
    // `own` it had: XDE has no part that also has components.
    static void movePartGeometry(XCAFDocRecord& record, const TDF_Label& part,
                                 const TopoDS_Shape& own);
    std::map<uint32_t, XCAFDocRecord> xcafDocs_;
    uint32_t nextXcafId_ = 1;
};
