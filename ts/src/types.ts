/**
 * Branded handle type — prevents passing raw numbers as shape IDs.
 * Obtain handles from kernel methods; release via {@link OcctKernel.release}.
 */
declare const ShapeHandleBrand: unique symbol;
export type ShapeHandle = number & { readonly [ShapeHandleBrand]: never };

/** Triangle mesh data produced by BRepMesh tessellation. */
export interface Mesh {
    /** XYZ interleaved vertex positions. Length = vertexCount * 3. */
    positions: Float32Array;
    /** XYZ interleaved vertex normals. Length = vertexCount * 3. */
    normals: Float32Array;
    /** Triangle indices into the positions/normals arrays. */
    indices: Uint32Array;
    /** Number of vertices (positions.length / 3). */
    vertexCount: number;
    /** Number of triangles (indices.length / 3). */
    triangleCount: number;
    /** Per-face triangle groups: [triStart, triCount, faceHash] triples. Present when using meshShape(). */
    faceGroups?: Int32Array | undefined;
    /**
     * Each face group's face by position, one per group: its index in
     * `getSubShapes(shape, "face")`. Unlike the group's hash, no two faces share
     * one. A face with no triangulation has no group, and a face that two parents
     * share has two, so a group's index is not always its face's position.
     * Present when using meshShape().
     */
    faceGroupsIndexed?: Int32Array | undefined;
    /** Number of face groups. Present when using meshShape(). */
    faceCount?: number | undefined;
}

/** Axis-aligned bounding box (AABB). */
export interface BoundingBox {
    xmin: number;
    ymin: number;
    zmin: number;
    xmax: number;
    ymax: number;
    zmax: number;
}

/** Options for `OcctKernel.getBoundingBox`. */
export interface BoundingBoxOptions {
    /**
     * `true` (the default) finds each surface's exact extrema, so the box is
     * the same whether or not the shape has been tessellated. `false` returns
     * a loose box from analytic extents and BSpline control hulls plus the
     * shape tolerance; it always contains the precise box and skips the
     * extremum search that makes unmeshed BSpline geometry slow.
     */
    precise?: boolean | undefined;
    /**
     * Bound the existing triangulation instead of the surfaces when the shape
     * has one. Faster, but only as tight as that mesh. Default: `false`.
     */
    useTriangulation?: boolean | undefined;
}

/** 3D point or direction vector. */
export interface Vec3 {
    x: number;
    y: number;
    z: number;
}

/**
 * A fillet radius for one edge: a constant radius, or one that runs linearly
 * from `start` at the edge's first vertex (its first curve parameter) to `end`
 * at its last. One end may be 0, running the fillet out to a point, where it
 * ends an open chain of tangent-continuous edges.
 */
export type FilletRadius = number | { readonly start: number; readonly end: number };

/**
 * A chamfer for one edge: one setback on both faces, or `distance1` on
 * `referenceFace` and `distance2` on the edge's other face. Without a
 * `referenceFace`, the edge's first adjacent face takes `distance1`.
 * Tangent-continuous edges are chamfered as one contour, so edges of such a
 * chain must ask for the same setback on each side: `{ distance1: 1,
 * distance2: 3 }` from the top face matches `{ distance1: 3, distance2: 1 }`
 * from the side face.
 */
export type ChamferDistance =
    | number
    | {
          readonly distance1: number;
          readonly distance2: number;
          readonly referenceFace?: ShapeHandle | undefined;
      };

/** Plane the drafted faces pivot about: they keep their section in it. */
export interface NeutralPlane {
    origin: Vec3;
    normal: Vec3;
}

/** Options for `offsetFaces` and `offsetFacesWithHistory`. */
export interface OffsetFacesOptions {
    /**
     * The distance of every face that is not selected and is not in the
     * tangent chain of a selected face. Defaults to 0: those faces stay where
     * they are.
     */
    others?: number;
}

/**
 * Length unit of a STEP file, or of an `XCAFDocument`. The kernel's own shapes
 * and its STEP imports are in millimeters.
 */
export type LengthUnit = "mm" | "cm" | "m" | "km" | "inch" | "ft" | "mi" | "mil" | "um" | "uin";

/**
 * STEP application protocol a file is written under: AP203 (configuration
 * controlled 3D design), AP214 (automotive design), or AP242 (managed
 * model-based 3D engineering).
 */
export type StepSchema = "AP203" | "AP214" | "AP242";

/** Options for STEP export. */
export interface StepExportOptions {
    /**
     * Unit the file's lengths are written in. The geometry is scaled on the way
     * out, so a 25.4 mm edge reads as 1 in an `"inch"` file and imports back as
     * 25.4 mm. Default: `"mm"`, except that an `XCAFDocument` writes the unit
     * its `setLengthUnit` declared.
     */
    unit?: LengthUnit | undefined;
    /**
     * Application protocol the file is written under (default `"AP214"`). The
     * header's FILE_SCHEMA names it, and the product and application-context
     * entities follow it.
     */
    schema?: StepSchema | undefined;
}

/**
 * Options controlling BRepMesh tessellation quality. A shape keeps its mesh, and
 * a later call returns that mesh when it is at least as fine as the options ask.
 * A mesh from a BREP file does not tell its angular deflection, so such a mesh
 * stays when only the angle asks for a finer one.
 */
export interface TessellateOptions {
    /** Maximum chord deviation from the true surface. Default: 0.1 */
    linearDeflection?: number | undefined;
    /** Maximum angular deviation in radians. Default: 0.5 */
    angularDeflection?: number | undefined;
    /**
     * Interpret `linearDeflection` relative to each edge's length
     * (scale-independent meshing) instead of as an absolute distance.
     */
    relative?: boolean | undefined;
}

/**
 * Where `wireframe` takes each edge's polyline from.
 *
 * - `"curve"` samples the edge's analytic curve at the requested chord
 *   deflection, independent of any mesh.
 * - `"triangulation"` reads the polygon BRepMesh stored on the edge when the
 *   shape was last meshed (`meshShape`, `tessellate`, `meshBatch`), so every
 *   point is a vertex of the adjacent face's mesh and the overlay never floats
 *   off a coarse surface. Edges without a stored polygon fall back to curve
 *   sampling, mirroring OCCT's own shaded-view wireframe.
 */
export type WireframeSource = "curve" | "triangulation";

/** Options controlling `wireframe` edge sampling. */
export interface WireframeOptions {
    /** Maximum chord deviation for curve-sampled edges. Default: 0.1 */
    deflection?: number | undefined;
    /** Polyline source. Default: `"curve"` */
    source?: WireframeSource | undefined;
}

/** Options for {@link OcctKernel.approximatePoints}. */
export interface ApproximatePointsOptions {
    /**
     * Largest distance from a point to the curve. Default `1e-3`. It must be above
     * 0 with one of the other options. Without them, a tolerance of 0 or less gives
     * a cubic through each point.
     */
    tolerance?: number | undefined;
    /**
     * Smallest degree to try, at least 1. Not used with `smoothing`. Default `3`,
     * or `maxDegree` when that is lower.
     */
    minDegree?: number | undefined;
    /**
     * Largest degree to try, at most 14. With `smoothing`, it must be from 6 to 14.
     * Default `8`, or `minDegree` when that is higher.
     */
    maxDegree?: number | undefined;
    /**
     * Weights of the curve's length, curvature and torsion. OCCT then makes a
     * curve with a small weighted sum of the three. Such a curve can be farther
     * from the points than `tolerance`, mostly when there are many points.
     */
    smoothing?: readonly [length: number, curvature: number, torsion: number] | undefined;
}

/** Options for WASM module initialization. */
/** Emscripten module factory: the default export of the generated `occt-wasm.js` glue. */
export type OcctModuleFactory = (options: Record<string, unknown>) => Promise<unknown>;

export interface InitOptions {
    /**
     * Location of the WASM binary. Accepts:
     * - A string URL or filesystem path
     * - A `URL` object
     * - An `ArrayBuffer` or `Uint8Array` containing the WASM binary
     *
     * When omitted, the WASM file is auto-located next to the JS module
     * using `import.meta.url`.
     */
    wasm?: string | URL | ArrayBuffer | Uint8Array | undefined;

    /**
     * The Emscripten module factory, i.e. the default export of `occt-wasm.js`.
     *
     * By default `init()` imports `./occt-wasm.js` next to its own module. Pass
     * the factory when that relative import cannot resolve, as in a bundled
     * Web Worker that loads the glue from a URL. `wasm` still applies.
     * Not forwarded by `OcctWorker.spawn()`, since a function cannot cross
     * `postMessage`.
     *
     * @example
     * ```ts
     * const { default: createModule } = await import(/* webpackIgnore: true *\/ "/occt/occt-wasm.js");
     * const kernel = await OcctKernel.init({ createModule, wasm: "/occt/occt-wasm.wasm" });
     * ```
     */
    createModule?: OcctModuleFactory | undefined;

    /** @deprecated Use `wasm` instead. Browser URL to the .wasm file. */
    wasmUrl?: string | undefined;
    /** @deprecated Use `wasm` instead. Node.js filesystem path to the .wasm file. */
    wasmPath?: string | undefined;
}

// --- XCAF types ---

/**
 * RGB color with sRGB components in [0, 1], the space CSS and hex colors use
 * (`#808080` is `[128 / 255, 128 / 255, 128 / 255]`). A STEP file carries
 * these values as they are; glTF output gets the linear factors glTF expects.
 */
export type Color3 = [number, number, number];

/**
 * Branded label ID for type safety within an XCAF document.
 * Obtained from {@link XCAFDocument} methods; not interchangeable across documents.
 */
declare const LabelTagBrand: unique symbol;
export type LabelTag = number & { readonly [LabelTagBrand]: never };

/** Translation + rotation for positioning an assembly component. */
export interface Location {
    /** Translation along X. */
    tx?: number | undefined;
    /** Translation along Y. */
    ty?: number | undefined;
    /** Translation along Z. */
    tz?: number | undefined;
    /** Rotation around X in radians. */
    rx?: number | undefined;
    /** Rotation around Y in radians. */
    ry?: number | undefined;
    /** Rotation around Z in radians. */
    rz?: number | undefined;
}

/** Name and color to put on an XCAF label. */
export interface LabelOptions {
    /** Display name for the label. */
    name?: string | undefined;
    /** RGB color to assign to the shape label. */
    color?: Color3 | undefined;
}

/** Options for adding a root shape to an XCAF document. */
export interface AddShapeOptions extends LabelOptions {
    /**
     * Add a compound as an assembly of components rather than as one part.
     * See `XCAFDocument.addShape`.
     */
    assembly?: boolean | undefined;
}

/** Options for adding a child component to an assembly label. */
export interface AddChildOptions extends LabelOptions {
    /** Placement transform relative to the parent. */
    location?: Location | undefined;
}

/** Options for {@link XCAFDocument.addReference}. */
export interface AddReferenceOptions extends LabelOptions {
    /**
     * Placement relative to the parent, as a 3x4 row-major matrix
     * (`[r00,r01,r02,tx, r10,r11,r12,ty, r20,r21,r22,tz]`), the layout
     * `XCAFDocument.getLocation` returns. It must be rigid: a rotation and a
     * translation. Default: identity.
     */
    matrix?: readonly number[] | undefined;
}

/** Metadata for a label in an XCAF document. */
export interface LabelInfo {
    /** Numeric label ID within the document. */
    labelId: number;
    /** Display name (empty string if unset). */
    name: string;
    /**
     * Whether the label carries a color: one set with `setColor`, or the
     * surface (else curve) color a STEP import assigns.
     */
    hasColor: boolean;
    /** sRGB color (meaningful only when hasColor is true). */
    color: Color3;
    /** True if this label is an assembly (has child components). */
    isAssembly: boolean;
    /**
     * True if this label is a component: a placed reference to a part or
     * sub-assembly. Resolve it with `XCAFDocument.getReferredLabel` to reach
     * that label's name, sub-shapes and children.
     */
    isComponent: boolean;
    /** Associated shape handle, or null if the label has no shape. */
    shapeHandle: ShapeHandle | null;
}

/**
 * How glTF export names nodes and meshes, after the XCAF labels they come
 * from: the product (the part or assembly a label defines), the instance (the
 * component that places it), a fallback between the two, or both, as
 * `"Product [Instance]"`. `"productAndInstanceAndOcaf"` appends the label's
 * OCAF entry, and `"empty"` writes no name.
 */
export type GLTFNameFormat =
    | "empty"
    | "product"
    | "instance"
    | "instanceOrProduct"
    | "productOrInstance"
    | "productAndInstance"
    | "productAndInstanceAndOcaf";

/** Options for glTF export via XCAF. */
export interface GLTFExportOptions {
    /** Maximum chord deviation for mesh generation, in the document's unit. */
    linearDeflection?: number | undefined;
    /** Maximum angular deviation in radians for mesh generation. */
    angularDeflection?: number | undefined;
    /**
     * Unit the GLB's lengths are written in (default `"m"`, the unit glTF
     * specifies). The geometry is scaled from the unit the document declares,
     * so a 25.4 mm edge reads as 1 with `"inch"`; a document that declares no
     * unit is written unscaled. Any unit but meters departs from the glTF
     * specification.
     */
    unit?: LengthUnit | undefined;
    /** How nodes are named (default `"instanceOrProduct"`). */
    nodeNameFormat?: GLTFNameFormat | undefined;
    /** How meshes are named (default `"product"`). */
    meshNameFormat?: GLTFNameFormat | undefined;
    /**
     * Write texture coordinates (`TEXCOORD_0`) for every primitive, also for
     * parts without a texture (default `false`).
     */
    forceUVExport?: boolean | undefined;
}

/**
 * TopAbs_ShapeEnum values returned by getShapeType, in TopAbs ordinal order
 * (queryBatch indexes this array by the raw enum value). Single source of truth
 * for both the {@link ShapeType} union and runtime validation.
 */
export const SHAPE_TYPES = [
    "compound", "compsolid", "solid", "shell", "face", "wire", "edge", "vertex", "shape",
] as const;
/** TopAbs_ShapeEnum value returned by getShapeType. */
export type ShapeType = (typeof SHAPE_TYPES)[number];

/**
 * A kind of sub-shape to look for. The search does not look inside a shape that
 * it finds, so `"compound"` gives the outer compound and not the ones in it.
 */
export type SubShapeType = Exclude<ShapeType, "shape">;

/** TopAbs_Orientation values returned by shapeOrientation. */
export const SHAPE_ORIENTATIONS = ["forward", "reversed", "internal", "external"] as const;
/** TopAbs_Orientation value returned by shapeOrientation. */
export type ShapeOrientation = (typeof SHAPE_ORIENTATIONS)[number];

/** BRepClass_FaceClassifier results for a UV point relative to a face boundary. */
export const POINT_CLASSIFICATIONS = ["in", "on", "out"] as const;
/** BRepClass_FaceClassifier result for a UV point relative to a face boundary. */
export type PointClassification = (typeof POINT_CLASSIFICATIONS)[number];

/** Which extreme of a shape's bounding box to align to a target coordinate. */
export type AlignAnchor = "min" | "center" | "max";

/** Geom_Surface subclass identifier returned by surfaceType. */
export type SurfaceKind = "plane" | "cylinder" | "cone" | "sphere" | "torus" | "bspline" | "bezier" | "offset" | "revolution" | "extrusion" | (string & {});

/** Geom_Curve subclass identifier returned by curveType. */
export type CurveKind = "line" | "circle" | "ellipse" | "hyperbola" | "parabola" | "bspline" | "bezier" | "offset" | (string & {});

/** Transition mode for sweep operations (BRepBuilderAPI_MakeSweep). */
export enum TransitionMode {
    /** Transform the profile along the spine (default). */
    Transformed = 0,
    /** Apply right-corner transitions at spine vertices. */
    RightCorner = 1,
    /** Apply round-corner transitions at spine vertices. */
    RoundCorner = 2,
}

/** A thread's groove: a trapezoid in the meridian plane, for {@link OcctKernel.threadGroove}. */
export interface ThreadGroove {
    pitch: number;
    /** Along the axis. */
    length: number;
    /** The cylinder the groove is cut into. */
    coverRadius: number;
    rootRadius: number;
    /** Half the groove's width at the cover. Under half the pitch. */
    coverHalfWidth: number;
    /** Half its width at the root. Under `coverHalfWidth`. */
    rootHalfWidth: number;
    /** Where along the axis the groove's centre sits at angle 0. Defaults to 0. */
    phase?: number;
    /**
     * How far the groove may lie from the true helical groove, which its edges
     * and vertices carry as their tolerance. Defaults to `1e-6`. A coarser one
     * draws the helices with fewer spans, so the groove, any cut or fuse with
     * it, and its STEP export all come out lighter: an M5 × 0.8 groove 100
     * long cuts from its rod twice as fast at `1e-4` as at the default, and
     * its rod exports at half the size, with the groove's volume within 1e-5
     * of exact.
     *
     * At least `1e-7`, and under a hundredth of the root's width and of the
     * groove's depth: coarser than that, the cut checks valid but no longer
     * removes what it should.
     */
    tolerance?: number;
}

/** Profile-orientation mode for {@link OcctKernel.sweepOriented}. */
export enum SweepMode {
    /** Minimal-torsion parallel transport — profile does not rotate (corrected Frenet). */
    Fixed = 0,
    /** Profile follows the spine's principal normal (Frenet trihedron). */
    Frenet = 1,
    /** Profile keeps a caller-supplied up/binormal direction constant. */
    FixedUp = 2,
    /** Orientation driven by an auxiliary guide spine (requires `auxSpine`). */
    Auxiliary = 3,
    /** Profile keeps one orientation along the whole spine: it only moves. */
    Parallel = 4,
}

/** How the swept section relates to the guide spine (BRepFill_TypeOfContact). */
export enum SweepContact {
    /** The guide only orients the section; it does not touch the result. */
    None = 0,
    /** The section is widened to stay in contact with the guide; section width stays constant. */
    Contact = 1,
    /** The guide becomes a boundary of the swept surface; section width varies. */
    ContactOnBorder = 2,
}

/**
 * Approximation tolerances for the pipe-shell sweeps. All are absolute, not
 * relative to model size, so scaling the model by 10 and tightening the
 * tolerance by 10 are the same operation.
 */
export interface SweepToleranceOptions {
    /**
     * 3D approximation tolerance. OCCT's default is an absolute `1e-4`, which
     * binds in both directions.
     *
     * Models much larger than unit scale should raise it in proportion,
     * otherwise the surface approximation runs out of spans and the sweep
     * degrades or fails outright. Near unit scale that same default is the
     * accuracy floor, and lowering it is how you buy digits. On a 4x4 square
     * swept 20 along a guide encoding a 90 degree twist, whose exact volume is
     * 320, the relative error is 1.3e-5 at the default, 3.3e-9 at `1e-6` and
     * 6.2e-13 at `1e-9`, for roughly 2x and 4x the build time.
     *
     * The gain is monotonic by decade but not step to step, so measure on the
     * geometry you actually build rather than assuming tighter is better.
     */
    tol3d?: number;
    /** Boundary tolerance. OCCT's default is an absolute `1e-4`. */
    boundTol?: number;
    /** Angular tolerance in radians. OCCT's default is `1e-2`. */
    tolAngular?: number;
}

/**
 * One boundary edge of {@link OcctKernel.fillSurface}: a bare edge the face
 * only passes through, or an edge with the face it must meet smoothly.
 */
export type FillSurfaceBoundary =
    | ShapeHandle
    | {
          edge: ShapeHandle;
          /** The neighbouring face the filling meets along `edge`. */
          support: ShapeHandle;
          /** `"G1"` (tangent, the default) or `"G2"` (curvature continuous). */
          continuity?: "G1" | "G2";
      };

/**
 * Interior constraints and solver controls for {@link OcctKernel.fillSurface}.
 * Omitted controls take OCCT's defaults.
 */
export interface FillSurfaceOptions {
    /** Points the face must pass through. */
    points?: Vec3[];
    /** Edges the face must pass through that are not part of its boundary. */
    guides?: ShapeHandle[];
    /** A face whose surface seeds the solver, for patches far from planar. */
    initSurface?: ShapeHandle;
    /** Degree of the energy-minimizing surface. Default `3`. */
    degree?: number;
    /** Points sampled on each constraint curve. Default `15`. */
    pointsOnCurve?: number;
    /** Solver iterations. Default `2`. */
    iterations?: number;
    /** Let the solver favour one parametric direction. Default `false`. */
    anisotropy?: boolean;
    /** 2D tolerance. Default `1e-5`. */
    tolerance2d?: number;
    /** 3D tolerance. Default `1e-4`. */
    tolerance3d?: number;
    /** Angular tolerance in radians for tangent constraints. Default `1e-2`. */
    toleranceAngular?: number;
    /** Curvature tolerance for curvature constraints. Default `0.1`. */
    toleranceCurvature?: number;
    /** Highest degree of the approximating B-spline. Default `8`. */
    maxDegree?: number;
    /** Most segments of the approximating B-spline. Default `9`. */
    maxSegments?: number;
}

/**
 * Controls for {@link OcctKernel.sweepAdvanced} — the union of the orientation
 * controls of {@link OcctKernel.sweepOriented}, the corner transitions of
 * {@link OcctKernel.sweepPipeShell}, and the profile placement that neither
 * one exposes.
 */
export interface SweepAdvancedOptions extends SweepToleranceOptions {
    /** Profile-orientation mode. Defaults to {@link SweepMode.Fixed}. */
    mode?: SweepMode;
    /** Constant binormal for {@link SweepMode.FixedUp}. Defaults to +Z. */
    up?: Vec3;
    /** Guide wire. Required for {@link SweepMode.Auxiliary}, ignored otherwise. */
    auxSpine?: ShapeHandle;
    /**
     * {@link SweepMode.Auxiliary} only. Match spine and guide by curvilinear
     * abscissa rather than by parameter. Defaults to `false`. See
     * {@link SweepOrientedOptions.curvilinearEquivalence} for what the two
     * settings actually construct.
     */
    curvilinearEquivalence?: boolean;
    /**
     * {@link SweepMode.Auxiliary} only. How the section tracks the *guide
     * wire*. Defaults to {@link SweepContact.None}.
     *
     * Unrelated to {@link SweepAdvancedOptions.withContact}, which governs how
     * the profile sits on the *spine*.
     */
    guideContact?: SweepContact;
    /** Corner transition at spine vertices. Defaults to {@link TransitionMode.Transformed}. */
    transitionMode?: TransitionMode;
    /**
     * Translate the profile so it touches the spine before sweeping
     * (`BRepOffsetAPI_MakePipeShell::Add`'s `WithContact`). Defaults to
     * `false`, which sweeps the profile where the caller placed it.
     */
    withContact?: boolean;
    /**
     * Rotate the profile to stay orthogonal to the spine tangent (`Add`'s
     * `WithCorrection`). Defaults to `false`. A no-op on a straight spine.
     */
    withCorrection?: boolean;
}

/** Homothetic scaling law applied along the spine by {@link OcctKernel.sweepFull}. */
export enum SweepLaw {
    /** No scaling; the section keeps its authored size. */
    None = 0,
    /** Linear interpolation from 1 to `endFactor` (OCCT `Law_Linear`). */
    Linear = 1,
    /** S-curve with zero end derivatives, 1 to `endFactor` (OCCT `Law_S`). */
    SCurve = 2,
}

/**
 * Controls for {@link OcctKernel.sweepFull}: everything
 * {@link SweepAdvancedOptions} carries, plus the four `MakePipeShell` knobs
 * that entry point cannot reach.
 */
export interface SweepFullOptions extends SweepAdvancedOptions {
    /**
     * Surface the sweep follows, as a shape containing the spine
     * (`MakePipeShell::SetMode(SpineSupport)`). Replaces {@link
     * SweepAdvancedOptions.mode} when supplied, and raises if the shape is not
     * a valid support for the spine.
     */
    support?: ShapeHandle;
    /** Maximum degree of the approximating surfaces. OCCT default when omitted. */
    maxDegree?: number;
    /** Maximum number of spans. OCCT default when omitted. */
    maxSegments?: number;
    /** Scaling law along the spine. Defaults to {@link SweepLaw.None}. */
    law?: SweepLaw;
    /**
     * Parametric length the law spans — the spine length, matching OCCT's
     * `Law_Linear::Set(0, 1, length, endFactor)`. Required with a law.
     */
    lawLength?: number;
    /** Section scale at the end of the law. 1 leaves the section unscaled. */
    lawEndFactor?: number;
}

/**
 * Extra controls for {@link OcctKernel.sweepOriented}. The guide-wire fields
 * apply to {@link SweepMode.Auxiliary} only; the tolerances apply to every mode.
 */
export interface SweepOrientedOptions extends SweepToleranceOptions {
    /**
     * {@link SweepMode.Auxiliary} only. Match spine and guide by curvilinear
     * abscissa rather than by parameter. Defaults to `false`.
     *
     * The two settings are different constructions, not two qualities of the
     * same one. `false` orients each section by the plane through the spine
     * point and the guide (`GeomFill_GuideTrihedronPlan`); `true` matches
     * spine and guide by curvilinear abscissa and reparametrizes the spine
     * (`GeomFill_GuideTrihedronAC` over `BRepFill_ACRLaw`), which forces every
     * side surface to be approximated as a B-spline even when the exact
     * answer is planar.
     *
     * `false` is exact wherever the guide spans the spine, and it raises
     * rather than guessing when a section plane misses the guide. `true`
     * always produces something, but that something can be far off — a guide
     * covering only the middle of the spine yields a solid ~46% under true
     * volume instead of an error.
     */
    curvilinearEquivalence?: boolean;
    /** {@link SweepMode.Auxiliary} only. Defaults to {@link SweepContact.None}. */
    contact?: SweepContact;
}

/** How offset faces or edges meet at a joint: `shell`, `offset`, `offsetWire2D`. */
export enum JoinType {
    /** Arc interpolation at joints (default). */
    Arc = 0,
    /** Tangent extension at joints. */
    Tangent = 1,
    /** Intersection extension at joints. */
    Intersection = 2,
}

/** Boolean operation code for booleanPipeline. */
export enum BooleanOp {
    /** Union: combine volumes. */
    Fuse = 0,
    /** Subtraction: remove tool from base. */
    Cut = 1,
    /** Intersection: keep only overlapping volume. */
    Common = 2,
}

/**
 * OCCT's gluing option for {@link OcctKernel.booleanOp} and
 * {@link OcctKernel.split}. It skips face/face intersection where the
 * operands only touch along coinciding faces, which is faster but wrong if
 * those faces actually cross.
 */
export enum BooleanGlue {
    /** Full intersection (the default). */
    Off = 0,
    /** Operands share partially coinciding faces. */
    Shift = 1,
    /** Operands share whole faces. */
    Full = 2,
}

/** Options for {@link OcctKernel.booleanOp}. Every field is off by default. */
export interface BooleanOpOptions {
    glue?: BooleanGlue;
    /** Fuzzy tolerance in model units; nearly coincident geometry within it is merged. */
    fuzzyValue?: number;
    /** Unify same-domain faces and edges of the result within this angle (radians). */
    simplifyAngularTolerance?: number;
    /** Face hashes to track; the result's `modified`/`generated`/`deleted` cover them. */
    inputFaceHashes?: number[];
    /**
     * Upper bound the hashes were computed with. Required with `inputFaceHashes`.
     * A positive bound turns history on: the tracked faces plus every input
     * edge (`edgeModified`/`edgeGenerated`/`edgeDeleted`), so a bound with no
     * face hashes collects edge history alone. Left at 0, no history is collected.
     */
    hashUpperBound?: number;
}

/**
 * Options for {@link OcctKernel.split}. They mirror the option setters of
 * OCCT's `BRepAlgoAPI_Splitter` (including its `BRepAlgoAPI_BuilderAlgo` and
 * `BOPAlgo_Options` bases) that change the splitter's geometry behavior.
 * Defaults match the OCCT constructor defaults.
 *
 * Post-build simplification is not included: callers can compose it from
 * {@link OcctKernel.unifySameDomainWithin} on the returned shape.
 */
export interface SplitOptions {
    /** Fuzzy tolerance in model units; 0 (default) keeps OCCT's default tolerance. */
    fuzzyValue?: number;
    /** Gluing mode. Default `BooleanGlue.Off`. */
    glue?: BooleanGlue;
    /**
     * Non-destructive mode: argument shapes are not modified, and a copy of a
     * sub-shape is created in the result when it needs to be updated.
     * Default `false`.
     */
    nonDestructive?: boolean;
    /** Check input solids for inverted status. Default `true`. */
    checkInverted?: boolean;
}

/** UV parameter bounds of a face surface. */
export interface UVBounds {
    uMin: number;
    uMax: number;
    vMin: number;
    vMax: number;
}

/** A ray for {@link OcctKernel.castRays}: from `origin` to `origin + direction`. */
export interface Ray {
    origin: Vec3;
    /** The ray's direction, its length the ray's. */
    direction: Vec3;
}

/** Where a ray first crosses a shape's faces. */
export interface RayHit {
    /** The distance from the ray's origin. */
    distance: number;
    /** The crossing. */
    point: Vec3;
    /** The position of the face among the shape's faces, as `subShapesIndexed` counts them. */
    face: number;
}

/** Principal curvatures at a UV point on a face surface. */
export interface CurvatureData {
    /** Minimum principal curvature. */
    min: number;
    /** Maximum principal curvature. */
    max: number;
    /** Gaussian curvature (min * max). */
    gaussian: number;
    /** Mean curvature ((min + max) / 2). */
    mean: number;
}

/**
 * Which sub-shapes of one kind hold each sub-shape of a lower kind, all by
 * position: sub-shape `i`'s holders are `values[offsets[i]]` up to
 * `values[offsets[i + 1]]`, each once and ascending. `offsets` has one entry
 * more than there are sub-shapes. From {@link OcctKernel.ancestorsIndexed}.
 */
export interface IndexedAncestors {
    offsets: Int32Array;
    values: Int32Array;
}

/** Polyline edge data from wireframe tessellation. */
export interface EdgeData {
    /** XYZ interleaved edge sample points. Length = pointCount. */
    points: Float32Array;
    /** Per-edge groups: [pointStart, pointCount, edgeHash] triples. */
    edgeGroups: Int32Array;
    /**
     * Each edge group's edge by position, one per group: its index in
     * `getSubShapes(shape, "edge")`. Unlike the group's hash, no two edges share
     * one. An edge with nothing to draw, such as a degenerate one, has no group,
     * so a group's index is not always its edge's position.
     */
    edgeGroupsIndexed: Int32Array;
    /** Total number of floats in points (= number of XYZ coords). */
    pointCount: number;
    /** Number of distinct edges. */
    edgeCount: number;
}

/**
 * Shape history data from an operation that tracks face and edge evolution.
 * Faces are reported for the input face hashes passed in; to report every face,
 * pass every input face's hash (`subShapeHashes(shape, "face", bound)`), and
 * an empty list reports none. Edges are reported
 * for every edge of the input, best effort: if OCCT fails while answering for
 * an input's edges, that input contributes no edge entries and the operation
 * still succeeds. Where an input sub-shape the operation left untouched sits in
 * the result is `subShapesIndexed(result, input, type)`
 * ({@link OcctKernel.subShapesIndexed}).
 *
 * `modified`, `generated`, `edgeModified` and `edgeGenerated` are run-length
 * encoded as `[inputHash, count, resultHash, ...]`, one group per input shape
 * that has any. `deleted` and `edgeDeleted` are flat input hashes.
 * `edgeGenerated` holds result shapes of any type: a fillet's or chamfer's
 * face is reported there, under the input edge it replaces. A sweep's faces are
 * there too, under the profile edge that swept them, and `generated` holds the
 * solid a profile face swept into.
 *
 * `firstShape`, `lastShape` and `spineGenerated` are filled only by the sweeps
 * (extrude, revolve, pipe, sweep, loft); `spineGenerated` by pipe and sweep alone.
 *
 * Hash a wire's edges as {@link OcctKernel.getSubShapes} returns them, not the
 * edges given to {@link OcctKernel.makeWire}, which can copy an edge to share a
 * vertex.
 *
 * Hashes are remainders and two sub-shapes can share one. The `*Indexed` lists
 * say the same as their hash lists by position instead, so they never mix two
 * sub-shapes up. A position is 0-based, in the order
 * {@link OcctKernel.getSubShapes} returns that kind of sub-shape of its shape
 * (`TopExp::MapShapes` order). Inputs are numbered from 0 in the order the
 * operation reads them: its shape arguments in order, a boolean's arguments then
 * its tools, a loft's distinct wires. The indexed lists name only sub-shapes the
 * result holds, and a `kind` is a `TopAbs_ShapeEnum` value: 0 compound,
 * 1 compsolid, 2 solid, 3 shell, 4 face, 5 wire, 6 edge, 7 vertex.
 */
export interface EvolutionData {
    /** Result shape handle. */
    result: ShapeHandle;
    /** Face hashes from the input that were modified in the result. */
    modified: number[];
    /** New face hashes generated by the operation. */
    generated: number[];
    /** Face hashes from the input that no longer exist in the result. */
    deleted: number[];
    /** Edge hashes from the input that were modified in the result. */
    edgeModified: number[];
    /** Shapes generated from input edges, keyed by the input edge hash. */
    edgeGenerated: number[];
    /** Edge hashes from the input that no longer exist in the result. */
    edgeDeleted: number[];
    /** Result hashes of the faces capping the start of a sweep. Empty when it has none. */
    firstShape: number[];
    /** Result hashes of the faces capping the end of a sweep. Empty when it has none. */
    lastShape: number[];
    /**
     * The faces each spine edge and profile edge swept into together, encoded
     * as `[spineEdgeHash, profileEdgeHash, count, faceHash, ...]`.
     */
    spineGenerated: number[];
    /** `[hash, faceCount, edgeCount]` of each input, in input order. */
    inputShapes: number[];
    /** `[faceCount, edgeCount]` of the result. */
    resultCounts: number[];
    /** `modified` by position: `[input, face, count, kind, position, ...]`. */
    modifiedIndexed: number[];
    /** `generated` by position: `[input, face, count, kind, position, ...]`. */
    generatedIndexed: number[];
    /** `deleted` by position: `[input, face]` pairs. */
    deletedIndexed: number[];
    /** `edgeModified` by position: `[input, edge, count, kind, position, ...]`. */
    edgeModifiedIndexed: number[];
    /** `edgeGenerated` by position: `[input, edge, count, kind, position, ...]`. */
    edgeGeneratedIndexed: number[];
    /** `edgeDeleted` by position: `[input, edge]` pairs. */
    edgeDeletedIndexed: number[];
    /** `firstShape` by position: result face positions. */
    firstShapeIndexed: number[];
    /** `lastShape` by position: result face positions. */
    lastShapeIndexed: number[];
    /**
     * `spineGenerated` by position: `[spineEdge, profileEdge, count, face, ...]`,
     * the profile being input 0.
     */
    spineGeneratedIndexed: number[];
}

/** HLR (hidden line removal) projection result, split by visibility and edge category. */
export interface ProjectionData {
    /** Visible silhouette/outline edges. */
    visibleOutline: ShapeHandle;
    /** Visible smooth (tangent-continuous) edges. */
    visibleSmooth: ShapeHandle;
    /** Visible sharp (G1-discontinuous) edges. */
    visibleSharp: ShapeHandle;
    /** Hidden silhouette/outline edges. */
    hiddenOutline: ShapeHandle;
    /** Hidden smooth edges. */
    hiddenSmooth: ShapeHandle;
    /** Hidden sharp edges. */
    hiddenSharp: ShapeHandle;
}

/** NURBS/BSpline curve data extracted from an edge via Geom_BSplineCurve. */
export interface NurbsCurveData {
    /** Polynomial degree of the BSpline. */
    degree: number;
    /** True if the curve uses rational weights. */
    rational: boolean;
    /** True if the curve is periodic. */
    periodic: boolean;
    /** Knot values. */
    knots: number[];
    /** Knot multiplicities (same length as knots). */
    multiplicities: number[];
    /** Flat [x,y,z, x,y,z, ...] control point coordinates. */
    poles: number[];
    /** Control point weights (same count as poles/3). */
    weights: number[];
}

/**
 * A B-spline surface given exactly, for {@link OcctKernel.nurbsSurface}.
 * Knots strictly increase; multiplicities follow OCCT's rules (ends at most
 * `degree + 1` on a non-periodic surface, interior knots at most `degree`),
 * and they must account for exactly the poles given in that direction.
 */
export interface NurbsSurfaceInput {
    degreeU: number;
    degreeV: number;
    /** `poles[i][j]`: the `i`-th pole along u, `j`-th along v. */
    poles: Vec3[][];
    /** One positive weight per pole, in the same layout; omit for a non-rational surface. */
    weights?: number[][];
    knotsU: number[];
    knotsV: number[];
    /** Multiplicity of each knot in `knotsU`. */
    multiplicitiesU: number[];
    /** Multiplicity of each knot in `knotsV`. */
    multiplicitiesV: number[];
    /** Default `false`. */
    periodicU?: boolean;
    /** Default `false`. */
    periodicV?: boolean;
}

/**
 * A B-spline surface as {@link OcctKernel.surfaceData} reads it. `weights` is
 * present only on a rational surface. Pass it to {@link OcctKernel.nurbsSurface}
 * to build the same surface again.
 */
export interface NurbsSurfaceData extends NurbsSurfaceInput {
    periodicU: boolean;
    periodicV: boolean;
}

/**
 * Exact parameters of an edge's curve, from {@link OcctKernel.curveData}, with
 * the shape's location applied. `kind` matches {@link OcctKernel.curveType}.
 * `first` and `last` bound the edge on the curve. A `bspline` holds the whole
 * curve the edge lies on, and so does a `bezier`'s form, so `first` and `last`
 * still say which part it uses.
 *
 * The other kinds without exact parameters carry a B-spline form of the edge's
 * range when OCCT can convert them. Only those conversions can approximate: an
 * `offset` curve is fitted to a tolerance of 1e-4.
 */
export type CurveData = { first: number; last: number } & (
    | { kind: "line"; point: Vec3; direction: Vec3 }
    | { kind: "circle"; center: Vec3; axis: Vec3; xDirection: Vec3; radius: number }
    | { kind: "ellipse"; center: Vec3; axis: Vec3; majorDirection: Vec3; majorRadius: number; minorRadius: number }
    | { kind: "hyperbola"; center: Vec3; axis: Vec3; majorDirection: Vec3; majorRadius: number; minorRadius: number }
    | { kind: "parabola"; vertex: Vec3; axis: Vec3; xDirection: Vec3; focal: number }
    | { kind: "bspline"; bspline: NurbsCurveData }
    | { kind: "bezier" | "offset" | "other"; bspline?: NurbsCurveData }
);

/** The placement of an elementary surface. `isDirect` is false for a left-handed frame. */
export interface SurfaceFrame {
    location: Vec3;
    axis: Vec3;
    xDirection: Vec3;
    isDirect: boolean;
}

/**
 * Exact parameters of a face's surface, from {@link OcctKernel.surfaceData},
 * with the shape's location applied. `kind` matches
 * {@link OcctKernel.surfaceType}. A plane's `normal` is the surface's own and
 * ignores the face's orientation ({@link OcctKernel.shapeOrientation}).
 *
 * A `bspline` holds the whole surface the face lies on, and so does a `bezier`'s
 * form; {@link OcctKernel.uvBounds} says which part the face uses. The other kinds
 * without exact parameters can be unbounded, so their form covers the face's UV
 * bounds. Only those conversions can approximate: an `offset` surface is fitted to
 * a tolerance of 1e-4.
 */
export type SurfaceData =
    | ({ kind: "plane"; normal: Vec3 } & Omit<SurfaceFrame, "axis">)
    | ({ kind: "cylinder"; radius: number } & SurfaceFrame)
    | ({ kind: "cone"; refRadius: number; semiAngle: number } & SurfaceFrame)
    | ({ kind: "sphere"; radius: number } & SurfaceFrame)
    | ({ kind: "torus"; majorRadius: number; minorRadius: number } & SurfaceFrame)
    | { kind: "bspline"; bspline: NurbsSurfaceData }
    | { kind: "bezier" | "revolution" | "extrusion" | "offset" | "other"; bspline?: NurbsSurfaceData };

/** Result from queryBatch: aggregated shape properties. */
export interface ShapeQueryResult {
    bbox: BoundingBox;
    volume: number;
    area: number;
    centerOfMass: Vec3;
    shapeType: ShapeType;
    isValid: boolean;
}

/** Concatenated mesh data for multiple shapes, produced by meshBatch. */
export interface MeshBatchData {
    /** Interleaved XYZ positions for all shapes. */
    positions: Float32Array;
    /** Interleaved XYZ normals for all shapes. */
    normals: Float32Array;
    /** Triangle indices for all shapes. */
    indices: Uint32Array;
    /** Per-shape offsets: [posStart, posCount, idxStart, idxCount] quads. */
    shapeOffsets: Int32Array;
    /** Number of shapes in the batch. */
    shapeCount: number;
    /** Total vertex count across all shapes. */
    vertexCount: number;
    /** Total triangle count across all shapes. */
    triangleCount: number;
}

/**
 * Structured error codes for programmatic error handling.
 * Use `switch (error.code)` instead of parsing error message strings.
 */
export enum OcctErrorCode {
    /** Shape construction failed (Build()/IsDone() returned false). */
    ConstructionFailed = "CONSTRUCTION_FAILED",
    /** Boolean operation failed (fuse/cut/common/intersect/section). */
    BooleanFailed = "BOOLEAN_FAILED",
    /** Referenced shape ID does not exist in the arena. */
    InvalidShapeId = "INVALID_SHAPE_ID",
    /** Referenced XCAF label ID does not exist. */
    InvalidLabelId = "INVALID_LABEL_ID",
    /** Tessellation or meshing operation failed. */
    TessellationFailed = "TESSELLATION_FAILED",
    /** STEP/STL/BREP import or export failed. */
    ImportExportFailed = "IMPORT_EXPORT_FAILED",
    /** Shape healing or repair operation failed. */
    HealingFailed = "HEALING_FAILED",
    /** Operation attempted on a closed XCAF document. */
    DocumentClosed = "DOCUMENT_CLOSED",
    /** OCCT kernel raised an internal error (Standard_Failure). */
    KernelError = "KERNEL_ERROR",
    /**
     * The WebAssembly memory could not grow, for example because the browser
     * refused it more memory. The call stopped partway through, so the kernel's
     * state is undefined: dispose of it and create a new one with
     * `OcctKernel.init()`.
     */
    OutOfMemory = "OUT_OF_MEMORY",
    /** Error does not match any known pattern. */
    Unknown = "UNKNOWN",
}

/**
 * Typed error thrown when an OCCT operation fails.
 * The `operation` field identifies which kernel method raised the error.
 * The `code` field enables programmatic error handling via `switch`.
 *
 * @example
 * ```ts
 * try {
 *   kernel.fuse(a, b);
 * } catch (e) {
 *   if (e instanceof OcctError) {
 *     switch (e.code) {
 *       case OcctErrorCode.BooleanFailed:
 *         // retry with simpler geometry
 *         break;
 *       case OcctErrorCode.InvalidShapeId:
 *         // shape was already released
 *         break;
 *     }
 *   }
 * }
 * ```
 */
export class OcctError extends Error {
    /** Name of the kernel method that failed. */
    readonly operation: string;
    /** Structured error code for programmatic handling. */
    readonly code: OcctErrorCode;
    /**
     * For a fillet or chamfer OCCT could not build: the edges, as passed in,
     * that lie on a contour that failed. `undefined` when the kernel did not
     * report any.
     */
    readonly faultyEdges: readonly ShapeHandle[] | undefined;

    /**
     * @param options - `cause` is the error the kernel threw, such as the
     *     `WebAssembly.RuntimeError` of a trap.
     */
    constructor(operation: string, message: string, code?: OcctErrorCode, options?: ErrorOptions) {
        super(`${operation}: ${message}`, options);
        this.name = "OcctError";
        this.operation = operation;
        this.code = code ?? classifyError(operation, message);
        this.faultyEdges = parseFaultyEdges(message);
    }
}

/** Reads the facade's ` [faulty edges: 3,7]` suffix on a failed fillet/chamfer. */
function parseFaultyEdges(message: string): ShapeHandle[] | undefined {
    const match = /\[faulty edges: (\d+(?:,\d+)*)\]/.exec(message);
    return match?.[1]?.split(",").map((id) => Number(id) as ShapeHandle);
}

/** Operation categories used to infer error codes from context. */
const BOOLEAN_OPS = new Set(["fuse", "cut", "common", "intersect", "section", "sectionPlane", "fuseAll", "cutAll", "split", "splitWithOptions", "booleanOp", "booleanPipeline", "fuseWithHistory", "cutWithHistory", "intersectWithHistory"]);
const TESSELLATION_OPS = new Set(["tessellate", "wireframe", "meshShape", "meshBatch"]);
const IO_OPS = new Set(["importStep", "exportStep", "importStl", "exportStl", "toBREP", "fromBREP", "toBREPBinary", "fromBREPBinary", "xcafExportSTEP", "xcafImportSTEP", "xcafExportGLTF", "xcafExportGLB", "xcafExportGLBWithOptions"]);
const HEALING_OPS = new Set(["fixShape", "unifySameDomain", "unifySameDomainWithHistory", "healSolid", "healFace", "healWire", "fixFaceOrientations", "removeDegenerateEdges", "fixWireOnFace", "buildCurves3d"]);

/**
 * Classify an error into a structured code by matching known C++ error patterns
 * and operation context.
 */
function classifyError(operation: string, message: string): OcctErrorCode {
    const msg = message.toLowerCase();

    // The module's exception boundary reports an aborted heap growth.
    if (msg.startsWith("out of memory")) return OcctErrorCode.OutOfMemory;

    // Exact pattern matches from C++ facade
    if (msg.includes("invalid shape id")) return OcctErrorCode.InvalidShapeId;
    if (msg.includes("invalid label id")) return OcctErrorCode.InvalidLabelId;
    if (msg.includes("document is closed")) return OcctErrorCode.DocumentClosed;
    if (msg.includes("boolean operation failed")) return OcctErrorCode.BooleanFailed;
    if (msg.includes("construction failed")) return OcctErrorCode.ConstructionFailed;
    // sweepOriented reports MakePipeShell's status instead of the generic
    // "operation failed", but it is still a construction failure.
    if (msg.includes("does not intersect the guide wire")) return OcctErrorCode.ConstructionFailed;
    if (msg.includes("in contact with the guide wire")) return OcctErrorCode.ConstructionFailed;

    // Operation-category fallback
    if (BOOLEAN_OPS.has(operation)) return OcctErrorCode.BooleanFailed;
    if (TESSELLATION_OPS.has(operation)) return OcctErrorCode.TessellationFailed;
    if (IO_OPS.has(operation)) return OcctErrorCode.ImportExportFailed;
    if (HEALING_OPS.has(operation)) return OcctErrorCode.HealingFailed;

    // "operation failed" is the generic SetupShape/FilletLike pattern
    if (msg.includes("operation failed")) return OcctErrorCode.ConstructionFailed;

    // Unmatched errors from known OCCT operations are Standard_Failure propagations
    if (operation && operation !== "XCAFDocument") return OcctErrorCode.KernelError;

    return OcctErrorCode.Unknown;
}

/**
 * The facade's C++ throws reach JS as plain `Error`s carrying `what()`: the
 * module's exception boundary (`facade/js/exception_boundary.js`) converts and
 * frees each one before it leaves the Embind invoker.
 */
function messageOf(e: unknown): string {
    return e instanceof Error ? e.message : String(e);
}

/** {@link wrap} for an async operation: a rejection is classified and
 *  tagged with `operation` exactly as a synchronous throw would be. */
export async function wrapAsync<T>(operation: string, fn: () => Promise<T>): Promise<T> {
    try {
        return await fn();
    } catch (e: unknown) {
        return wrap(operation, () => {
            throw e;
        });
    }
}

/**
 * Run `fn`, re-throwing any failure as an {@link OcctError} tagged with the
 * given operation name. Shared by the kernel and the XCAF document so error
 * classification stays in one place.
 */
export function wrap<T>(operation: string, fn: () => T): T {
    try {
        return fn();
    } catch (e: unknown) {
        if (e instanceof OcctError) {
            // Already classified by an inner wrapped call. Preserve the original
            // (most-specific) code and just retag the operation, so re-wrapping
            // a passthrough like cacheStep/loadCached doesn't reclassify e.g.
            // ImportExportFailed down to KernelError.
            throw new OcctError(operation, e.message, e.code, { cause: e.cause });
        }
        // The C++ facade already prefixes its throws with the method name, and
        // OcctError prepends it again — drop the duplicate.
        const message = messageOf(e);
        const prefix = `${operation}: `;
        throw new OcctError(
            operation,
            message.startsWith(prefix) ? message.slice(prefix.length) : message,
            undefined,
            { cause: e },
        );
    }
}
