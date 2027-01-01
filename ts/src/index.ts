/**
 * occt-wasm — OCCT compiled to WASM with clean TypeScript bindings.
 *
 * @example
 * ```ts
 * import { OcctKernel } from 'occt-wasm';
 *
 * const kernel = await OcctKernel.init();
 * const box = kernel.makeBox(10, 20, 30);
 * const mesh = kernel.tessellate(box);
 * console.log(`${mesh.triangleCount} triangles`);
 * kernel.release(box);
 * ```
 */

export {
    BooleanGlue,
    BooleanOp,
    JoinType,
    OcctError,
    OcctErrorCode,
    SweepContact,
    SweepLaw,
    SweepMode,
    TransitionMode,
    type AddChildOptions,
    type AddReferenceOptions,
    type AddShapeOptions,
    type AlignAnchor,
    type ApproximatePointsOptions,
    type BooleanOpOptions,
    type BoundingBox,
    type BoundingBoxOptions,
    type ChamferDistance,
    type Color3,
    type CurveData,
    type CurveKind,
    type CurvatureData,
    type EdgeData,
    type EvolutionData,
    type FillSurfaceBoundary,
    type FillSurfaceOptions,
    type FilletRadius,
    type GLTFExportOptions,
    type GLTFNameFormat,
    type IndexedAncestors,
    type InitOptions,
    type LabelInfo,
    type LabelOptions,
    type LabelTag,
    type LengthUnit,
    type Location,
    type Mesh,
    type MeshBatchData,
    type NeutralPlane,
    type NurbsCurveData,
    type NurbsSurfaceData,
    type NurbsSurfaceInput,
    type OcctModuleFactory,
    type OffsetFacesOptions,
    type ShapeQueryResult,
    type PointClassification,
    type ProjectionData,
    type Ray,
    type RayHit,
    type ShapeHandle,
    type ShapeOrientation,
    type ShapeType,
    type SurfaceData,
    type SurfaceFrame,
    type SurfaceKind,
    type SweepAdvancedOptions,
    type SweepFullOptions,
    type SweepOrientedOptions,
    type ThreadGroove,
    type StepExportOptions,
    type StepSchema,
    type SplitOptions,
    type SubShapeType,
    type SweepToleranceOptions,
    type TessellateOptions,
    type UVBounds,
    type Vec3,
    type WireframeOptions,
    type WireframeSource,
} from "./types.js";

export { XCAFDocument, type EmscriptenFS } from "./xcaf-document.js";
import { XCAFDocument as XCAFDocumentImpl } from "./xcaf-document.js";

export {
    renderMultiviewSVG,
    renderShapeSVG,
    type MultiviewSvgOptions,
    type SvgViewOptions,
    type ViewName,
} from "./svg.js";

export {
    renderMultiviewPNG,
    renderShapePNG,
    type MultiviewPngOptions,
    type PngViewOptions,
} from "./png.js";
import {
    renderMultiviewPNG as renderMultiviewPNGImpl,
    renderShapePNG as renderShapePNGImpl,
    type MultiviewPngOptions,
    type PngViewOptions,
} from "./png.js";
import {
    renderMultiviewSVG as renderMultiviewSVGImpl,
    renderShapeSVG as renderShapeSVGImpl,
    type MultiviewSvgOptions,
    type SvgViewOptions,
    type ViewName,
} from "./svg.js";

import type {
    AlignAnchor,
    ApproximatePointsOptions,
    BoundingBox,
    ChamferDistance,
    CurveData,
    CurveKind,
    CurvatureData,
    EdgeData,
    EvolutionData,
    FillSurfaceBoundary,
    FillSurfaceOptions,
    FilletRadius,
    IndexedAncestors,
    InitOptions,
    Mesh,
    MeshBatchData,
    NeutralPlane,
    NurbsCurveData,
    NurbsSurfaceData,
    NurbsSurfaceInput,
    OffsetFacesOptions,
    PointClassification,
    ProjectionData,
    Ray,
    RayHit,
    ShapeHandle,
    ShapeQueryResult,
    ShapeOrientation,
    ShapeType,
    StepExportOptions,
    SplitOptions,
    SubShapeType,
    SurfaceData,
    SurfaceFrame,
    SurfaceKind,
    SweepAdvancedOptions,
    SweepFullOptions,
    SweepOrientedOptions,
    ThreadGroove,
    TessellateOptions,
    WireframeOptions,
    BoundingBoxOptions,
    BooleanOp,
    BooleanOpOptions,
    UVBounds,
    Vec3,
} from "./types.js";
import { BooleanGlue, JoinType, SweepContact, SweepLaw, SweepMode, TransitionMode, wrap, wrapAsync } from "./types.js";
import { SHAPE_TYPES, SHAPE_ORIENTATIONS, POINT_CLASSIFICATIONS } from "./types.js";
import type {
    OcctWasmModule,
    OcctRawKernel,
    RawMeshData,
    RawEvolutionData,
    RawCurveData,
    RawNurbsCurveData,
    RawNurbsSurfaceData,
    EmbindVectorU32,
    EmbindVectorF64,
    EmbindVectorI32,
} from "./raw-types.js";

// The raw Embind type surface lives in raw-types.ts. Re-export the two public
// entry types so getRawModule()/getRawKernel() consumers keep their types.
export type { OcctWasmModule, OcctRawKernel } from "./raw-types.js";

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

function handle(id: number): ShapeHandle {
    return id as ShapeHandle;
}

async function importModuleFactory(): Promise<unknown> {
    // @ts-expect-error -- occt-wasm.js is generated at build time, no .d.ts
    const imported = await import("./occt-wasm.js");
    return imported.default;
}

/**
 * The facade's code for a join type. Its codes order Intersection before
 * Tangent, unlike the enum, and brepjs sends them directly. A value outside
 * the enum would cross as 0, which is Arc, so it throws.
 */
function rawJoinCode(joinType: JoinType): number {
    switch (joinType) {
        case JoinType.Arc:
            return 0;
        case JoinType.Intersection:
            return 1;
        case JoinType.Tangent:
            return 2;
        default:
            throw new Error(`joinType must be a JoinType, got ${String(joinType)}`);
    }
}

/**
 * {@link rawJoinCode} for the 3D offsets. OCCT's `BRepOffset_MakeOffset` has
 * no Tangent join, and the facade's own message names the raw codes, which a
 * caller of the enum cannot use.
 */
function solidJoinCode(joinType: JoinType): number {
    if (joinType === JoinType.Tangent) {
        throw new Error("joinType must be JoinType.Arc or JoinType.Intersection: OCCT's 3D offsets have no Tangent join");
    }
    return rawJoinCode(joinType);
}

/** One value per item: a per-item list is copied (the kernel checks its length), a single value repeated. */
function perItem<T>(count: number, value: T | readonly T[]): T[] {
    return Array.isArray(value) ? [...(value as readonly T[])] : new Array<T>(count).fill(value as T);
}

/** The raw start/end radius arrays `filletRadii` takes. */
function filletRadiusArrays(count: number, radius: FilletRadius | readonly FilletRadius[]): { start: number[]; end: number[] } {
    const radii = perItem(count, radius);
    return {
        start: radii.map((r) => (typeof r === "number" ? r : r.start)),
        end: radii.map((r) => (typeof r === "number" ? r : r.end)),
    };
}

/** The raw distance and reference-face arrays `chamferDistances` takes; face 0 selects the default. */
function chamferArrays(
    count: number,
    distance: ChamferDistance | readonly ChamferDistance[],
): { distances1: number[]; distances2: number[]; faces: number[] } {
    const specs = perItem(count, distance);
    return {
        distances1: specs.map((d) => (typeof d === "number" ? d : d.distance1)),
        distances2: specs.map((d) => (typeof d === "number" ? d : d.distance2)),
        faces: specs.map((d) => (typeof d === "number" ? 0 : (d.referenceFace ?? 0))),
    };
}

// The neutral plane `draft` used before it took one: XY through the origin.
const DEFAULT_NEUTRAL_PLANE: NeutralPlane = {
    origin: { x: 0, y: 0, z: 0 },
    normal: { x: 0, y: 0, z: 1 },
};

// Allowed values for the closed string-union enums returned by the kernel,
// derived from the single source of truth in types.ts so they can't drift.
// (SurfaceKind/CurveKind are open unions — `string & {}` — so any string is
// valid by design and needs no check.)
const SHAPE_TYPE_VALUES = new Set<string>(SHAPE_TYPES);
const SHAPE_ORIENTATION_VALUES = new Set<string>(SHAPE_ORIENTATIONS);
const POINT_CLASSIFICATION_VALUES = new Set<string>(POINT_CLASSIFICATIONS);

/**
 * Coerce a raw kernel string into a closed union, throwing if the kernel ever
 * returns an unexpected value instead of silently casting it into a lie. Called
 * inside `wrap(...)`, so the throw surfaces as a classified `OcctError`.
 */
function asEnum<T extends string>(value: string, allowed: ReadonlySet<string>, label: string): T {
    if (!allowed.has(value)) {
        throw new Error(`unexpected ${label} from kernel: "${value}"`);
    }
    return value as T;
}

/**
 * Safety net: releases the raw Embind kernel if an OcctKernel instance is
 * garbage-collected without being disposed. Prefer `using` or explicit
 * `kernel[Symbol.dispose]()` — the FinalizationRegistry is a last resort.
 */
const kernelRegistry = new FinalizationRegistry<OcctRawKernel>((raw) => {
    try {
        raw.releaseAll();
        raw.delete();
    } catch {
        // Already disposed — ignore.
    }
});

// ---------------------------------------------------------------------------
// OcctKernel
// ---------------------------------------------------------------------------

/**
 * OCCT kernel compiled to WASM. Arena-based shape management
 * with branded handle types for type safety.
 *
 * Create via `OcctKernel.init()`. Dispose via `kernel[Symbol.dispose]()` or
 * the `using` keyword. A FinalizationRegistry safety net catches leaked
 * instances, but deterministic disposal is strongly preferred.
 */
export class OcctKernel {
    readonly #raw: OcctRawKernel;
    readonly #module: OcctWasmModule;

    private constructor(module: OcctWasmModule) {
        this.#module = module;
        this.#raw = new module.OcctKernel();
        kernelRegistry.register(this, this.#raw, this);
    }

    /**
     * Initialize the WASM module and create a kernel instance.
     *
     * @example
     * ```ts
     * // Auto-detect (works in browser, Node.js, and Workers):
     * const kernel = await OcctKernel.init();
     *
     * // Explicit WASM location:
     * const kernel = await OcctKernel.init({ wasm: '/path/to/occt-wasm.wasm' });
     *
     * // From pre-fetched binary:
     * const binary = await fetch('/occt-wasm.wasm').then(r => r.arrayBuffer());
     * const kernel = await OcctKernel.init({ wasm: binary });
     * ```
     */
    static async init(options?: InitOptions): Promise<OcctKernel> {
        const createModule = (options?.createModule ?? (await importModuleFactory())) as (
            opts: Record<string, unknown>,
        ) => Promise<OcctWasmModule>;

        const moduleOpts: Record<string, unknown> = {};

        // Resolve the WASM source: new `wasm` option > legacy `wasmUrl`/`wasmPath`
        const wasmSource = options?.wasm ?? options?.wasmUrl ?? options?.wasmPath;

        if (wasmSource instanceof ArrayBuffer || wasmSource instanceof Uint8Array) {
            // Pre-loaded binary — pass directly to Emscripten
            // For Uint8Array views with non-zero byteOffset, slice to get the correct region
            const bytes = wasmSource instanceof Uint8Array
                ? wasmSource.buffer.slice(wasmSource.byteOffset, wasmSource.byteOffset + wasmSource.byteLength)
                : wasmSource;
            moduleOpts["wasmBinary"] = bytes;
        } else if (wasmSource) {
            // String or URL — use locateFile
            const location = wasmSource instanceof URL ? wasmSource.href : wasmSource;
            moduleOpts["locateFile"] = (path: string) => {
                if (path.endsWith(".wasm")) return location;
                return path;
            };
        }
        // When no source is given, Emscripten's default locateFile resolves
        // relative to the JS module URL, which works when .wasm is co-located.

        const module = await createModule(moduleOpts);
        return new OcctKernel(module);
    }

    // =======================================================================
    // Primitives
    // =======================================================================

    /** Create an axis-aligned box solid with the given dimensions (BRepPrimAPI_MakeBox).
     * @throws OcctError if dimensions are non-positive */
    makeBox(dx: number, dy: number, dz: number): ShapeHandle {
        return wrap("makeBox", () => handle(this.#raw.makeBox(dx, dy, dz)));
    }

    /** Create a box solid from two opposite corner points.
     * @throws OcctError if corners are coincident */
    makeBoxFromCorners(corner1: Vec3, corner2: Vec3): ShapeHandle {
        return wrap("makeBoxFromCorners", () =>
            handle(this.#raw.makeBoxFromCorners(
                corner1.x, corner1.y, corner1.z,
                corner2.x, corner2.y, corner2.z,
            )),
        );
    }

    /** Create a cylinder solid centered on the Z axis (BRepPrimAPI_MakeCylinder).
     * @throws OcctError */
    makeCylinder(radius: number, height: number): ShapeHandle {
        return wrap("makeCylinder", () => handle(this.#raw.makeCylinder(radius, height)));
    }

    /** Create a sphere solid at the origin (BRepPrimAPI_MakeSphere).
     * @throws OcctError */
    makeSphere(radius: number): ShapeHandle {
        return wrap("makeSphere", () => handle(this.#raw.makeSphere(radius)));
    }

    /** Create a cone (or truncated cone) solid along the Z axis (BRepPrimAPI_MakeCone).
     * @param r1 - bottom radius
     * @param r2 - top radius (0 for a full cone)
     * @throws OcctError */
    makeCone(r1: number, r2: number, height: number): ShapeHandle {
        return wrap("makeCone", () => handle(this.#raw.makeCone(r1, r2, height)));
    }

    /** Create a torus solid at the origin (BRepPrimAPI_MakeTorus).
     * @throws OcctError */
    makeTorus(majorRadius: number, minorRadius: number): ShapeHandle {
        return wrap("makeTorus", () => handle(this.#raw.makeTorus(majorRadius, minorRadius)));
    }

    /**
     * Infinite half-space solid bounded by the plane through `origin` with the
     * given `normal`. The solid fills the side the normal points into — useful
     * as an unbounded boolean cutting tool.
     */
    halfSpace(origin: Vec3, normal: Vec3): ShapeHandle {
        return wrap("halfSpace", () =>
            handle(this.#raw.halfSpace(origin.x, origin.y, origin.z, normal.x, normal.y, normal.z)),
        );
    }

    /** Create an ellipsoid solid at the origin by scaling a sphere.
     * @param rx - radius along X
     * @param ry - radius along Y
     * @param rz - radius along Z
     * @throws OcctError */
    makeEllipsoid(rx: number, ry: number, rz: number): ShapeHandle {
        return wrap("makeEllipsoid", () => handle(this.#raw.makeEllipsoid(rx, ry, rz)));
    }

    /** Create a rectangular planar face on the XY plane at the origin.
     * @throws OcctError */
    makeRectangle(width: number, height: number): ShapeHandle {
        return wrap("makeRectangle", () => handle(this.#raw.makeRectangle(width, height)));
    }

    // =======================================================================
    // Booleans
    // =======================================================================

    /** Boolean union (BRepAlgoAPI_Fuse). Combines two shapes into one.
     * @throws OcctError */
    fuse(a: ShapeHandle, b: ShapeHandle): ShapeHandle {
        return wrap("fuse", () => handle(this.#raw.fuse(a, b)));
    }

    /** Boolean subtraction (BRepAlgoAPI_Cut). Removes b from a.
     * @throws OcctError */
    cut(a: ShapeHandle, b: ShapeHandle): ShapeHandle {
        return wrap("cut", () => handle(this.#raw.cut(a, b)));
    }

    /** Boolean intersection (BRepAlgoAPI_Common). Keeps only the overlapping volume.
     * @throws OcctError */
    common(a: ShapeHandle, b: ShapeHandle): ShapeHandle {
        return wrap("common", () => handle(this.#raw.common(a, b)));
    }

    /** Boolean intersection — alias for common (BRepAlgoAPI_Common).
     * @throws OcctError */
    intersect(a: ShapeHandle, b: ShapeHandle): ShapeHandle {
        return wrap("intersect", () => handle(this.#raw.intersect(a, b)));
    }

    /** Compute the intersection edges/vertices of two shapes (BRepAlgoAPI_Section).
     * @returns A compound of edges/vertices at the intersection
     * @throws OcctError */
    section(a: ShapeHandle, b: ShapeHandle): ShapeHandle {
        return wrap("section", () => handle(this.#raw.section(a, b)));
    }

    /**
     * Section `shape` with the infinite plane through `origin` with the given
     * `normal`. Returns a compound of the intersection edges.
     *
     * The plane overload of {@link OcctKernel.section}: no face has to be built
     * and sized to span the shape. The edges keep their analytic geometry — the
     * section of a cylinder is a circle edge with an exact radius — so lengths
     * and areas measured from the result do not carry a tessellation error.
     * @throws OcctError */
    sectionPlane(shape: ShapeHandle, origin: Vec3, normal: Vec3): ShapeHandle {
        return wrap("sectionPlane", () =>
            handle(
                this.#raw.sectionPlane(shape, origin.x, origin.y, origin.z, normal.x, normal.y, normal.z),
            ),
        );
    }

    /** Fuse all shapes in the array into a single shape.
     * @throws OcctError */
    fuseAll(shapes: ShapeHandle[]): ShapeHandle {
        return wrap("fuseAll", () => {
            return this.#withU32(shapes, (vec) => handle(this.#raw.fuseAll(vec)));
        });
    }

    /** Subtract all tool shapes from the base shape.
     * @throws OcctError */
    cutAll(shape: ShapeHandle, tools: ShapeHandle[]): ShapeHandle {
        return wrap("cutAll", () => {
            return this.#withU32(tools, (vec) => handle(this.#raw.cutAll(shape, vec)));
        });
    }

    /**
     * Split a shape using tool shapes as splitting surfaces
     * (`BRepAlgoAPI_Splitter`). With no options this calls the plain `split`
     * entry point; with options it forwards the splitter's fuzzy, glue,
     * non-destructive and check-inverted setters.
     * @returns A compound of the split fragments
     * @throws OcctError */
    split(shape: ShapeHandle, tools: ShapeHandle[], options: SplitOptions = {}): ShapeHandle {
        const { fuzzyValue, glue, nonDestructive, checkInverted } = options;
        const hasOptions = [fuzzyValue, glue, nonDestructive, checkInverted]
            .some((value) => value !== undefined);
        return wrap("split", () => {
            return this.#withU32(tools, (vec) => {
                if (!hasOptions) {
                    return handle(this.#raw.split(shape, vec));
                }
                return handle(
                    this.#raw.splitWithOptions(
                        shape,
                        vec,
                        fuzzyValue ?? 0,
                        glue ?? BooleanGlue.Off,
                        nonDestructive ?? false,
                        checkInverted ?? true,
                    ),
                );
            });
        });
    }

    /**
     * General-fuse cell selection: the union of all regions covered by two or
     * more of the inputs. Unlike {@link fuseAll} (which keeps every cell), this
     * keeps only the overlap regions via BOPAlgo_CellsBuilder.
     */
    intersectionCells(shapes: ShapeHandle[]): ShapeHandle {
        return wrap("intersectionCells", () => {
            return this.#withU32(shapes, (vec) => handle(this.#raw.intersectionCells(vec)));
        });
    }

    // =======================================================================
    // Modeling
    // =======================================================================

    /** Extrude a shape along a direction vector (BRepPrimAPI_MakePrism).
     * @param dx - extrusion vector X component
     * @param dy - extrusion vector Y component
     * @param dz - extrusion vector Z component
     * @throws OcctError */
    extrude(shape: ShapeHandle, dx: number, dy: number, dz: number): ShapeHandle {
        return wrap("extrude", () => handle(this.#raw.extrude(shape, dx, dy, dz)));
    }

    /** Revolve a shape around an axis (BRepPrimAPI_MakeRevol).
     * @param axis - rotation axis defined by a point and direction
     * @param angleRad - sweep angle in radians (2*PI for full revolution)
     * @throws OcctError */
    revolve(
        shape: ShapeHandle,
        axis: { point: Vec3; direction: Vec3 },
        angleRad: number,
    ): ShapeHandle {
        return wrap("revolve", () =>
            handle(this.#raw.revolve(
                shape,
                axis.point.x, axis.point.y, axis.point.z,
                axis.direction.x, axis.direction.y, axis.direction.z,
                angleRad,
            )),
        );
    }

    /**
     * Fillet edges of a solid in one BRepFilletAPI_MakeFillet operation.
     *
     * @param radius - One radius for every edge, or one per edge (an array as
     *     long as `edges`). Each is a constant radius or a `{ start, end }` pair
     *     that varies linearly along the edge. Tangent-continuous edges form one
     *     fillet whose radius cannot jump, so two such edges that meet must
     *     agree on the radius at their shared vertex; an edge of the chain left
     *     out blends between its neighbours' radii. A taper may run out to 0
     *     only at an open end of its chain, never at a joint inside it or on a
     *     closed loop.
     * @throws OcctError, naming the edges of any contour that could not be built,
     *     of a tangent joint whose radii disagree, or with a 0 the fillet continues past
     */
    fillet(solid: ShapeHandle, edges: ShapeHandle[], radius: FilletRadius | readonly FilletRadius[]): ShapeHandle {
        return wrap("fillet", () => {
            if (typeof radius === "number") {
                return this.#withU32(edges, (vec) => handle(this.#raw.fillet(solid, vec, radius)));
            }
            const { start, end } = filletRadiusArrays(edges.length, radius);
            return this.#withU32(edges, (edgeVec) =>
                this.#withF64(start, (startVec) =>
                    this.#withF64(end, (endVec) => handle(this.#raw.filletRadii(solid, edgeVec, startVec, endVec))),
                ),
            );
        });
    }

    /**
     * Chamfer edges of a solid in one BRepFilletAPI_MakeChamfer operation.
     *
     * @param distance - One setback for every edge, or one per edge (an array
     *     as long as `edges`). Each is a symmetric distance or an asymmetric
     *     `{ distance1, distance2, referenceFace? }`; see {@link ChamferDistance}.
     * @throws OcctError, naming the edges of any contour that could not be built
     */
    chamfer(solid: ShapeHandle, edges: ShapeHandle[], distance: ChamferDistance | readonly ChamferDistance[]): ShapeHandle {
        return wrap("chamfer", () => {
            if (typeof distance === "number") {
                return this.#withU32(edges, (vec) => handle(this.#raw.chamfer(solid, vec, distance)));
            }
            const { distances1, distances2, faces } = chamferArrays(edges.length, distance);
            return this.#withU32(edges, (edgeVec) =>
                this.#withF64(distances1, (d1) =>
                    this.#withF64(distances2, (d2) =>
                        this.#withU32(faces, (faceVec) =>
                            handle(this.#raw.chamferDistances(solid, edgeVec, d1, d2, faceVec)),
                        ),
                    ),
                ),
            );
        });
    }

    /**
     * Chamfer edges by a setback `distance` on a reference face and an angle
     * from that face, in one operation.
     *
     * @param distance - One distance, or one per edge.
     * @param angleDeg - One angle in degrees (strictly between 0 and 90), or one per edge.
     * @param referenceFaces - One face per edge, each adjacent to its edge.
     *     Omitted, every edge uses its first adjacent face. Tangent-continuous
     *     edges share one chamfer. Measured from faces on opposite sides, theirs
     *     must make the same setbacks all along the chain, and both faces must
     *     run straight away from the edge.
     * @throws OcctError
     */
    chamferDistAngle(
        solid: ShapeHandle,
        edges: ShapeHandle[],
        distance: number | readonly number[],
        angleDeg: number | readonly number[],
        referenceFaces?: readonly ShapeHandle[],
    ): ShapeHandle {
        return wrap("chamferDistAngle", () => {
            if (typeof distance === "number" && typeof angleDeg === "number" && referenceFaces === undefined) {
                return this.#withU32(edges, (vec) => handle(this.#raw.chamferDistAngle(solid, vec, distance, angleDeg)));
            }
            const distances = perItem(edges.length, distance);
            const angles = perItem(edges.length, angleDeg);
            const faces = referenceFaces ? [...referenceFaces] : [];
            return this.#withU32(edges, (edgeVec) =>
                this.#withF64(distances, (d) =>
                    this.#withF64(angles, (a) =>
                        this.#withU32(faces, (faceVec) =>
                            handle(this.#raw.chamferDistAngles(solid, edgeVec, d, a, faceVec)),
                        ),
                    ),
                ),
            );
        });
    }

    /** Apply an asymmetric (two-distance) chamfer to a single edge
     * (BRepFilletAPI_MakeChamfer): `distance1` is set back on the reference face,
     * `distance2` on the edge's other adjacent face. Omit `referenceFace` to use
     * the first face adjacent to the edge; pass one (or swap the two distances)
     * to control which side gets `distance1`. A given `referenceFace` must be
     * adjacent to `edge`.
     * @throws OcctError */
    chamferAsymmetric(
        solid: ShapeHandle,
        edge: ShapeHandle,
        distance1: number,
        distance2: number,
        referenceFace?: ShapeHandle,
    ): ShapeHandle {
        return wrap("chamferAsymmetric", () =>
            handle(this.#raw.chamferAsymmetric(solid, edge, distance1, distance2, referenceFace ?? 0)),
        );
    }

    /**
     * Hollow a solid by removing the listed faces and offsetting remaining
     * faces inward by `thickness`. A negative `thickness` grows the walls
     * outward. Throws if nothing is left of the solid, if the depth is too
     * large for the solid (the walls are thinner than the depth, or a convex
     * curve is tighter than it), if the result is the input as it was, or if
     * the result is not a valid solid while the input is valid.
     *
     * OCCT cannot grow the walls outward around a concave edge. There the
     * shell is the offset of the solid, less the solid, less all that lies past
     * the plane of each open face. That needs open faces that are flat faces of
     * the solid, a solid that does not reach past their planes, and no other
     * face on those planes. {@link OcctKernel.shellWithHistory} has no such
     * fallback and throws.
     *
     * @param tolerance - OCCT precision for the thick-solid reconstruction.
     *     Use `1e-6` for precise shells (matches brepjs default); `1e-3` is a
     *     coarser legacy value that survives more inputs but produces
     *     different topology than brepjs.
     * @param joinType - How the walls meet where the offset faces move apart.
     *     `JoinType.Arc` (the default) rounds those edges with a radius equal
     *     to `thickness`; `JoinType.Intersection` extends the faces until they
     *     meet and keeps the edges sharp. OCCT's 3D offsets do not implement
     *     `JoinType.Tangent`, so the type excludes it, and the method throws
     *     for it.
     */
    shell(solid: ShapeHandle, facesToRemove: ShapeHandle[], thickness: number,
          tolerance: number, joinType: JoinType.Arc | JoinType.Intersection = JoinType.Arc): ShapeHandle {
        return wrap("shell", () => {
            return this.#withU32(facesToRemove, (vec) => handle(joinType === JoinType.Arc
                ? this.#raw.shell(solid, vec, thickness, tolerance)
                : this.#raw.shellWithJoin(solid, vec, thickness, tolerance, solidJoinCode(joinType))));
        });
    }

    /**
     * Offset all faces of a solid by `distance`. A compound around one shape,
     * as a boolean result can be, offsets as that shape. Throws if the offset
     * leaves no shape. An inward offset also throws if nothing is left of the
     * solid or if the result is the input as it was. Any offset throws if the
     * result is not a valid solid while the input is valid.
     *
     * @param tolerance - OCCT precision for the offset reconstruction. Use
     *     `1e-6` for precise offsets (matches brepjs default); `1e-3` is a
     *     coarser legacy value.
     * @param joinType - How faces meet where they move apart: `JoinType.Arc`
     *     (the default) rounds, `JoinType.Intersection` stays sharp. See
     *     {@link OcctKernel.shell}.
     */
    offset(solid: ShapeHandle, distance: number, tolerance: number,
           joinType: JoinType.Arc | JoinType.Intersection = JoinType.Arc): ShapeHandle {
        return wrap("offset", () => handle(joinType === JoinType.Arc
            ? this.#raw.offset(solid, distance, tolerance)
            : this.#raw.offsetWithJoin(solid, distance, tolerance, solidJoinCode(joinType))));
    }

    /**
     * Move faces of a solid along their normals, as a "move face" or "offset
     * face" feature does. The faces around a moved face extend or trim to meet
     * it, and the edges stay sharp. Use it to add clearance to a bore or a
     * pocket, or to grow a boss. A compound around one solid, as a boolean
     * result can be, offsets as that solid.
     *
     * A face's distance also moves every face that is tangent to it, through
     * any number of tangent faces. Thus a fillet stays tangent to the face it
     * blends. Two selected faces in one tangent chain must have the same
     * distance.
     *
     * When no face moves, the result is a new handle to the solid. Throws if a
     * face is not a face of the solid, if a distance moves a face past the
     * faces around it, or if the result is not a valid solid.
     *
     * @param faces - A face of `solid`, or several.
     * @param distance - One distance, or one for each face. A positive distance
     *     moves a face out of the material, and a negative one moves it in:
     *     `-0.2` on a bore wall makes the bore 0.2 larger in radius.
     * @param tolerance - OCCT precision for the offset reconstruction. Use
     *     `1e-6` for precise offsets (matches brepjs default).
     * @param options - `others` moves every other face by that distance.
     * @throws OcctError naming two faces of one tangent chain with different
     *     distances
     */
    offsetFaces(
        solid: ShapeHandle,
        faces: ShapeHandle | readonly ShapeHandle[],
        distance: number | readonly number[],
        tolerance: number,
        options: OffsetFacesOptions = {},
    ): ShapeHandle {
        return wrap("offsetFaces", () => {
            const faceList: ShapeHandle[] = Array.isArray(faces) ? [...(faces as readonly ShapeHandle[])] : [faces as ShapeHandle];
            return this.#withU32(faceList, (faceVec) =>
                this.#withF64(perItem(faceList.length, distance), (distanceVec) =>
                    handle(this.#raw.offsetFaces(solid, faceVec, distanceVec, options.others ?? 0, tolerance)),
                ),
            );
        });
    }

    /**
     * Stretch a shape at a plane. The part on the `normal` side of the plane
     * through `origin` moves by `distance` along `normal`. The faces that cross
     * the plane get longer or shorter, so they stay joined to the part that
     * moves. A negative distance takes out a slab of that thickness behind the
     * plane. Use it to make a part longer or shorter and keep its fillets,
     * holes, and pockets as they are.
     *
     * The shape between the plane and its moved copy must be a prism along
     * `normal`. Each face that crosses that slab must be a plane parallel to
     * `normal`, a cylinder with its axis along `normal`, or an extrusion along
     * `normal`. The result has the same faces, edges, and vertices as the
     * shape. When `distance` is 0, the result is a new handle to the shape.
     *
     * @param normal - The direction of the move. It does not need to be a unit
     *     vector.
     * @throws OcctError naming the face, edge, or vertex that makes the slab
     *     something other than a prism
     */
    stretch(shape: ShapeHandle, origin: Vec3, normal: Vec3, distance: number): ShapeHandle {
        return wrap("stretch", () =>
            handle(this.#raw.stretch(shape, origin.x, origin.y, origin.z, normal.x, normal.y, normal.z, distance)),
        );
    }

    /**
     * Move a planar face of a shape along its outward normal, and stretch the
     * shape behind it to stay joined. A positive distance moves the face out of
     * the material, and a negative one moves it in.
     *
     * The shape stretches at the prism section behind the face that is nearest
     * to it, as {@link OcctKernel.stretch} does at a plane. Thus everything
     * between the face and that section moves with the face: on a box with
     * rounded vertical edges, the end wall and its two rounds move, and the
     * rounds keep their radius. A negative distance skips a section that is
     * not longer than the distance. When `distance` is 0, the result is a new
     * handle to the shape.
     *
     * @param face - A planar face of `shape`.
     * @throws OcctError when no section behind the face is a prism along its
     *     normal, or when a negative distance is longer than that section
     */
    stretchFace(shape: ShapeHandle, face: ShapeHandle, distance: number): ShapeHandle {
        return wrap("stretchFace", () => handle(this.#raw.stretchFace(shape, face, distance)));
    }

    /**
     * Tilt faces of a shape by a draft angle, all in one
     * BRepOffsetAPI_DraftAngle operation (planar, cylindrical and conical
     * faces only).
     *
     * @param faces - A face of `shape`, or several. Faces of an earlier result
     *     are rejected: draft them together in one call instead.
     * @param angleRad - One angle in radians, or one per face. A positive angle
     *     removes material on the side `direction` points to.
     * @param direction - The pull (demolding) direction.
     * @param neutralPlane - The plane where each face keeps its section.
     *     Defaults to the XY plane through the origin.
     * @throws OcctError naming a face that cannot be drafted
     */
    draft(
        shape: ShapeHandle,
        faces: ShapeHandle | readonly ShapeHandle[],
        angleRad: number | readonly number[],
        direction: Vec3,
        neutralPlane: NeutralPlane = DEFAULT_NEUTRAL_PLANE,
    ): ShapeHandle {
        return wrap("draft", () => {
            const faceList: ShapeHandle[] = Array.isArray(faces) ? [...(faces as readonly ShapeHandle[])] : [faces as ShapeHandle];
            const { origin, normal } = neutralPlane;
            return this.#withU32(faceList, (faceVec) =>
                this.#withF64(perItem(faceList.length, angleRad), (angleVec) =>
                    handle(this.#raw.draftFaces(
                        shape, faceVec, angleVec,
                        direction.x, direction.y, direction.z,
                        origin.x, origin.y, origin.z,
                        normal.x, normal.y, normal.z,
                    )),
                ),
            );
        });
    }

    // =======================================================================
    // Sweeps
    // =======================================================================

    pipe(profile: ShapeHandle, spine: ShapeHandle): ShapeHandle {
        return wrap("pipe", () => handle(this.#raw.pipe(profile, spine)));
    }

    simplePipe(profile: ShapeHandle, spine: ShapeHandle): ShapeHandle {
        return wrap("simplePipe", () => handle(this.#raw.simplePipe(profile, spine)));
    }

    /**
     * Loft a solid (or shell) through a sequence of wire profiles.
     *
     * @param ruled - When `true`, sections are joined by ruled (linear)
     *     surfaces; when `false`, by smooth B-spline surfaces. The two modes
     *     produce dramatically different topology for the same input.
     */
    loft(wires: ShapeHandle[], isSolid: boolean, ruled: boolean): ShapeHandle {
        return wrap("loft", () => {
            return this.#withU32(wires, (vec) => handle(this.#raw.loft(vec, isSolid, ruled)));
        });
    }

    loftWithVertices(wires: ShapeHandle[], isSolid: boolean, ruled: boolean, startVertex: ShapeHandle, endVertex: ShapeHandle): ShapeHandle {
        return wrap("loftWithVertices", () => {
            return this.#withU32(wires, (vec) => handle(this.#raw.loftWithVertices(vec, isSolid, ruled, startVertex, endVertex)));
        });
    }

    /**
     * Cut a round channel along each edge, where {@link fillet} would round it
     * off: the solid less everything within `radius` of the edges, as a circle
     * swept along them would cut it. On an edge where two faces meet at a right
     * angle, that leaves a quarter-round scoop. The edges may be curved, as the
     * rim of a cylinder or a hole is.
     *
     * Edges that meet in pairs are swept as one chain with mitered corners, so
     * a pocket's rim comes out sharp at its inner corners. Where a chain ends
     * against a flat face that its edge runs into at a slant, the scoop runs on
     * to that face, within the face, and no further. At any other end it stops
     * square, as it does at a wall that rises from the end of the edge or at a
     * face within 3 degrees of the edge's direction.
     *
     * An edge of an inside corner is scooped on all three quarters of the
     * round, as that is the part of it inside the solid.
     *
     * Throws if an edge is not between two faces of the solid, if an edge has
     * a corner inside it (split it there first), or if nothing is left. It
     * also throws where the scoop would cross itself: the radius is not less
     * than the radius of a curved edge, two parts of a chain are closer than
     * twice the radius, or an edge is too short for the corners at its ends.
     */
    filletConcave(solid: ShapeHandle, edges: ShapeHandle[], radius: number): ShapeHandle {
        return wrap("filletConcave", () =>
            this.#withU32(edges, (vec) => handle(this.#raw.filletConcave(solid, vec, radius))),
        );
    }

    sweep(wire: ShapeHandle, spine: ShapeHandle, transitionMode: TransitionMode = TransitionMode.Transformed): ShapeHandle {
        return wrap("sweep", () => handle(this.#raw.sweep(wire, spine, transitionMode)));
    }

    sweepPipeShell(profile: ShapeHandle, spine: ShapeHandle, freenet = false, smooth = true): ShapeHandle {
        return wrap("sweepPipeShell", () => handle(this.#raw.sweepPipeShell(profile, spine, freenet, smooth)));
    }

    /**
     * Sweep a profile wire along a spine wire with explicit profile-orientation
     * control. `up` is required for {@link SweepMode.FixedUp} (the constant
     * binormal direction); `auxSpine` is required for {@link SweepMode.Auxiliary}
     * (the guide wire). Both are ignored for the other modes.
     *
     * In `options`, `curvilinearEquivalence` and `contact` apply to
     * {@link SweepMode.Auxiliary} only; the tolerances apply to every mode and
     * are absolute, not relative to model size. See
     * {@link SweepOrientedOptions}.
     */
    sweepOriented(
        profile: ShapeHandle,
        spine: ShapeHandle,
        mode: SweepMode = SweepMode.Fixed,
        up: Vec3 = { x: 0, y: 0, z: 1 },
        auxSpine?: ShapeHandle,
        options: SweepOrientedOptions = {},
    ): ShapeHandle {
        return wrap("sweepOriented", () =>
            handle(
                this.#raw.sweepOriented(
                    profile,
                    spine,
                    mode,
                    up.x,
                    up.y,
                    up.z,
                    auxSpine ?? 0,
                    options.curvilinearEquivalence ?? false,
                    options.contact ?? SweepContact.None,
                    options.tol3d ?? 0,
                    options.boundTol ?? 0,
                    options.tolAngular ?? 0,
                ),
            ),
        );
    }

    /**
     * Sweep a profile along a spine with the full control surface: the
     * orientation modes of {@link OcctKernel.sweepOriented}, the corner
     * transitions of {@link OcctKernel.sweepPipeShell}, and the profile
     * placement neither of them exposes.
     *
     * Prefer this for new code. The other two remain for callers bound to
     * their existing raw arity.
     */
    sweepAdvanced(
        profile: ShapeHandle,
        spine: ShapeHandle,
        options: SweepAdvancedOptions = {},
    ): ShapeHandle {
        const up = options.up ?? { x: 0, y: 0, z: 1 };
        return wrap("sweepAdvanced", () =>
            handle(
                this.#raw.sweepAdvanced(
                    profile,
                    spine,
                    options.mode ?? SweepMode.Fixed,
                    up.x,
                    up.y,
                    up.z,
                    options.auxSpine ?? 0,
                    options.curvilinearEquivalence ?? false,
                    options.guideContact ?? SweepContact.None,
                    options.transitionMode ?? TransitionMode.Transformed,
                    options.withContact ?? false,
                    options.withCorrection ?? false,
                    options.tol3d ?? 0,
                    options.boundTol ?? 0,
                    options.tolAngular ?? 0,
                ),
            ),
        );
    }

    /**
     * Sweep with the complete control surface: everything
     * {@link OcctKernel.sweepAdvanced} accepts, plus a spine support surface,
     * the approximation budget, and a homothetic scaling law.
     *
     * Prefer this for new code. The narrower sweep entry points remain for
     * callers bound to their existing raw arity.
     */
    sweepFull(profile: ShapeHandle, spine: ShapeHandle, options: SweepFullOptions = {}): ShapeHandle {
        const up = options.up ?? { x: 0, y: 0, z: 1 };
        const law = options.law ?? SweepLaw.None;
        if (law !== SweepLaw.None && options.lawLength === undefined) {
            throw new Error("sweepFull: lawLength is required when a law is set");
        }
        return wrap("sweepFull", () =>
            handle(
                this.#raw.sweepFull(
                    profile,
                    spine,
                    options.mode ?? SweepMode.Fixed,
                    up.x,
                    up.y,
                    up.z,
                    options.auxSpine ?? 0,
                    options.curvilinearEquivalence ?? false,
                    options.guideContact ?? SweepContact.None,
                    options.transitionMode ?? TransitionMode.Transformed,
                    options.withContact ?? false,
                    options.withCorrection ?? false,
                    options.tol3d ?? 0,
                    options.boundTol ?? 0,
                    options.tolAngular ?? 0,
                    options.support ?? 0,
                    options.maxDegree ?? 0,
                    options.maxSegments ?? 0,
                    law,
                    options.lawLength ?? 0,
                    options.lawEndFactor ?? 1,
                ),
            ),
        );
    }

    draftPrism(shape: ShapeHandle, dx: number, dy: number, dz: number, angleDeg: number): ShapeHandle {
        return wrap("draftPrism", () => handle(this.#raw.draftPrism(shape, dx, dy, dz, angleDeg)));
    }

    // =======================================================================
    // Construction
    // =======================================================================

    makeVertex(x: number, y: number, z: number): ShapeHandle {
        return wrap("makeVertex", () => handle(this.#raw.makeVertex(x, y, z)));
    }

    makeEdge(v1: ShapeHandle, v2: ShapeHandle): ShapeHandle {
        return wrap("makeEdge", () => handle(this.#raw.makeEdge(v1, v2)));
    }

    makeLineEdge(start: Vec3, end: Vec3): ShapeHandle {
        return wrap("makeLineEdge", () =>
            handle(this.#raw.makeLineEdge(start.x, start.y, start.z, end.x, end.y, end.z)),
        );
    }

    /**
     * Create a full circle edge. It starts and ends along `xDir`, projected into
     * the plane normal to `normal`; without `xDir`, OCCT picks the start from the
     * normal alone.
     * @throws OcctError if the radius is negative or `normal` is zero. With `xDir`,
     * also if the radius is 0, or if `xDir` is zero or parallel to `normal`
     */
    makeCircleEdge(center: Vec3, normal: Vec3, radius: number, xDir?: Vec3): ShapeHandle {
        if (xDir) {
            return wrap("makeCircleEdge", () =>
                handle(this.#raw.makeCircleEdgeOriented(
                    center.x, center.y, center.z,
                    normal.x, normal.y, normal.z,
                    xDir.x, xDir.y, xDir.z,
                    radius,
                )),
            );
        }
        return wrap("makeCircleEdge", () =>
            handle(this.#raw.makeCircleEdge(
                center.x, center.y, center.z,
                normal.x, normal.y, normal.z,
                radius,
            )),
        );
    }

    makeCircleArc(center: Vec3, normal: Vec3, radius: number, startAngle: number, endAngle: number): ShapeHandle {
        return wrap("makeCircleArc", () =>
            handle(this.#raw.makeCircleArc(
                center.x, center.y, center.z,
                normal.x, normal.y, normal.z,
                radius, startAngle, endAngle,
            )),
        );
    }

    makeArcEdge(start: Vec3, mid: Vec3, end: Vec3): ShapeHandle {
        return wrap("makeArcEdge", () =>
            handle(this.#raw.makeArcEdge(
                start.x, start.y, start.z,
                mid.x, mid.y, mid.z,
                end.x, end.y, end.z,
            )),
        );
    }

    makeEllipseEdge(center: Vec3, normal: Vec3, majorRadius: number, minorRadius: number): ShapeHandle {
        return wrap("makeEllipseEdge", () =>
            handle(this.#raw.makeEllipseEdge(
                center.x, center.y, center.z,
                normal.x, normal.y, normal.z,
                majorRadius, minorRadius,
            )),
        );
    }

    /**
     * Create an elliptical arc edge. The major axis runs along `xDir`, projected
     * into the plane normal to `normal`; without `xDir`, OCCT picks it from the
     * normal alone.
     * @throws OcctError if `xDir` is parallel to `normal`
     */
    makeEllipseArc(center: Vec3, normal: Vec3, majorRadius: number, minorRadius: number, startAngle: number, endAngle: number, xDir?: Vec3): ShapeHandle {
        if (xDir) {
            return wrap("makeEllipseArc", () =>
                handle(this.#raw.makeEllipseArcOriented(
                    center.x, center.y, center.z,
                    normal.x, normal.y, normal.z,
                    xDir.x, xDir.y, xDir.z,
                    majorRadius, minorRadius,
                    startAngle, endAngle,
                )),
            );
        }
        return wrap("makeEllipseArc", () =>
            handle(this.#raw.makeEllipseArc(
                center.x, center.y, center.z,
                normal.x, normal.y, normal.z,
                majorRadius, minorRadius,
                startAngle, endAngle,
            )),
        );
    }

    /**
     * Create a hyperbolic arc edge. The hyperbola is centered at `center` with
     * the given `majorRadius` and `minorRadius` in the plane defined by `normal`.
     * `startParam` and `endParam` are hyperbolic parameters (not angles).
     * @throws OcctError if a value is not finite, a direction is zero, radii are non-positive,
     *   `startParam >= endParam`, or the arc ends overflow
     */
    makeHyperbolaArc(center: Vec3, normal: Vec3, majorRadius: number, minorRadius: number, startParam: number, endParam: number, xDir?: Vec3): ShapeHandle {
        if (xDir) {
            return wrap("makeHyperbolaArc", () =>
                handle(this.#raw.makeHyperbolaArcOriented(
                    center.x, center.y, center.z,
                    normal.x, normal.y, normal.z,
                    xDir.x, xDir.y, xDir.z,
                    majorRadius, minorRadius,
                    startParam, endParam,
                )),
            );
        }
        return wrap("makeHyperbolaArc", () =>
            handle(this.#raw.makeHyperbolaArc(
                center.x, center.y, center.z,
                normal.x, normal.y, normal.z,
                majorRadius, minorRadius,
                startParam, endParam,
            )),
        );
    }

    /**
     * Create a parabolic arc edge. The parabola has its vertex at `vertex` with
     * the given `focal` distance in the plane defined by `normal`.
     * `startParam` and `endParam` are parabolic parameters (not angles).
     * @throws OcctError if a value is not finite, a direction is zero, focal is non-positive,
     *   or `startParam >= endParam`
     */
    makeParabolaArc(vertex: Vec3, normal: Vec3, focal: number, startParam: number, endParam: number, xDir?: Vec3): ShapeHandle {
        if (xDir) {
            return wrap("makeParabolaArc", () =>
                handle(this.#raw.makeParabolaArcOriented(
                    vertex.x, vertex.y, vertex.z,
                    normal.x, normal.y, normal.z,
                    xDir.x, xDir.y, xDir.z,
                    focal,
                    startParam, endParam,
                )),
            );
        }
        return wrap("makeParabolaArc", () =>
            handle(this.#raw.makeParabolaArc(
                vertex.x, vertex.y, vertex.z,
                normal.x, normal.y, normal.z,
                focal,
                startParam, endParam,
            )),
        );
    }

    makeBezierEdge(controlPoints: Vec3[]): ShapeHandle {
        return wrap("makeBezierEdge", () => {
            const flat = this.#flattenPoints(controlPoints);
            try { return handle(this.#raw.makeBezierEdge(flat)); }
            finally { flat.delete(); }
        });
    }

    makeBSplineEdge(
        poles: number[],
        weights: number[],
        knots: number[],
        multiplicities: number[],
        degree: number,
        periodic = false,
    ): ShapeHandle {
        return wrap("makeBSplineEdge", () =>
            this.#withF64(poles, (polesVec) =>
                this.#withF64(weights, (weightsVec) =>
                    this.#withF64(knots, (knotsVec) =>
                        this.#withI32(multiplicities, (multsVec) =>
                            handle(this.#raw.makeBSplineEdge(polesVec, weightsVec, knotsVec, multsVec, degree, periodic)),
                        ),
                    ),
                ),
            ),
        );
    }

    makeTangentArc(start: Vec3, tangent: Vec3, end: Vec3): ShapeHandle {
        return wrap("makeTangentArc", () =>
            handle(this.#raw.makeTangentArc(
                start.x, start.y, start.z,
                tangent.x, tangent.y, tangent.z,
                end.x, end.y, end.z,
            )),
        );
    }

    makeHelixWire(origin: Vec3, axis: Vec3, pitch: number, height: number, radius: number): ShapeHandle {
        return wrap("makeHelixWire", () =>
            handle(this.#raw.makeHelixWire(
                origin.x, origin.y, origin.z,
                axis.x, axis.y, axis.z,
                pitch, height, radius,
            )),
        );
    }

    /**
     * A helix with an explicit handedness: right-handed (the default) winds
     * counter-clockwise about `axis` as it climbs, left-handed clockwise. The
     * two are mirror images over the same pitch, height and radius.
     *
     * Prefer this for new code. {@link OcctKernel.makeHelixWire} remains for
     * callers bound to its existing raw arity, and is always right-handed.
     */
    makeHelixWireHanded(
        origin: Vec3,
        axis: Vec3,
        pitch: number,
        height: number,
        radius: number,
        leftHanded = false,
    ): ShapeHandle {
        return wrap("makeHelixWireHanded", () =>
            handle(this.#raw.makeHelixWireHanded(
                origin.x, origin.y, origin.z,
                axis.x, axis.y, axis.z,
                pitch, height, radius, leftHanded,
            )),
        );
    }

    /**
     * The solid a right-handed thread removes from a cylinder, built from its
     * known curves rather than swept, so cutting it needs no intersection to
     * be found. It runs `length` along `axis` from `origin`, and its cover
     * faces lie on the cylinder of `coverRadius` about that axis: a root
     * outside the cover is a tapped hole's groove, one inside a shaft's.
     * The ends are flat, level with `origin` and `length`.
     *
     * Faces come in order: cover, lower flank, root, upper flank, in patches
     * of under a turn, then the end at `origin` and the end at `length`.
     *
     * `groove.tolerance` trades accuracy for a lighter solid: see
     * {@link ThreadGroove.tolerance}.
     */
    threadGroove(origin: Vec3, axis: Vec3, groove: ThreadGroove): ShapeHandle {
        return wrap("threadGroove", () =>
            handle(this.#raw.threadGrooveWithTolerance(
                origin.x, origin.y, origin.z,
                axis.x, axis.y, axis.z,
                groove.pitch, groove.length, groove.coverRadius, groove.rootRadius,
                groove.coverHalfWidth, groove.rootHalfWidth, groove.phase ?? 0,
                groove.tolerance ?? 0,
            )),
        );
    }

    makeWire(edges: ShapeHandle[]): ShapeHandle {
        return wrap("makeWire", () => {
            return this.#withU32(edges, (vec) => handle(this.#raw.makeWire(vec)));
        });
    }

    makeFace(wire: ShapeHandle): ShapeHandle {
        return wrap("makeFace", () => handle(this.#raw.makeFace(wire)));
    }

    makeNonPlanarFace(wire: ShapeHandle): ShapeHandle {
        return wrap("makeNonPlanarFace", () => handle(this.#raw.makeNonPlanarFace(wire)));
    }

    /**
     * Fill a closed boundary with a smooth face (OCCT's N-sided filling).
     * Bare edges are matched in position only; an edge given with a
     * `support` face is met tangentially (or with matching curvature), so the
     * filling blends into its neighbour. `options.points` and
     * `options.guides` pull the interior through given points and curves.
     */
    fillSurface(boundary: FillSurfaceBoundary[], options: FillSurfaceOptions = {}): ShapeHandle {
        return wrap("fillSurface", () => {
            const free: ShapeHandle[] = [];
            const supported: ShapeHandle[] = [];
            const supports: ShapeHandle[] = [];
            const orders: number[] = [];
            for (const b of boundary) {
                if (typeof b === "number") {
                    free.push(b);
                } else {
                    supported.push(b.edge);
                    supports.push(b.support);
                    orders.push(b.continuity === "G2" ? 2 : 1);
                }
            }
            const o = options;
            const tuned = [
                o.degree, o.pointsOnCurve, o.iterations, o.anisotropy, o.tolerance2d, o.tolerance3d,
                o.toleranceAngular, o.toleranceCurvature, o.maxDegree, o.maxSegments,
            ].some((v) => v !== undefined);
            const params = tuned
                ? [
                      o.degree ?? 3, o.pointsOnCurve ?? 15, o.iterations ?? 2, o.anisotropy ? 1 : 0,
                      o.tolerance2d ?? 1e-5, o.tolerance3d ?? 1e-4, o.toleranceAngular ?? 1e-2,
                      o.toleranceCurvature ?? 0.1, o.maxDegree ?? 8, o.maxSegments ?? 9,
                  ]
                : [];
            const points = this.#flattenPoints(o.points ?? []);
            try {
                return this.#withU32(free, (freeVec) =>
                    this.#withU32(supported, (supportedVec) =>
                        this.#withU32(supports, (supportsVec) =>
                            this.#withI32(orders, (ordersVec) =>
                                this.#withU32(o.guides ?? [], (guidesVec) =>
                                    this.#withF64(params, (paramsVec) =>
                                        handle(
                                            this.#raw.fillSurface(
                                                freeVec, supportedVec, supportsVec, ordersVec, guidesVec,
                                                points, o.initSurface ?? 0, paramsVec,
                                            ),
                                        ),
                                    ),
                                ),
                            ),
                        ),
                    ),
                );
            } finally {
                points.delete();
            }
        });
    }

    /**
     * An edge lying on `face`'s surface through `points`, which are first
     * approximated by a curve within `tolerance`. Points off the surface are
     * projected onto it. `closed` joins the last point back to the first.
     */
    edgeOnSurface(face: ShapeHandle, points: Vec3[], tolerance = 1e-3, closed = false): ShapeHandle {
        return wrap("edgeOnSurface", () => {
            const flat = this.#flattenPoints(points);
            try { return handle(this.#raw.edgeOnSurface(face, flat, tolerance, closed)); }
            finally { flat.delete(); }
        });
    }

    /**
     * Build an edge on `face`'s surface through `points2d`, points in the
     * face's (u, v) parameter plane interpolated by a 2D B-spline through
     * `params` (uniform parameters from 0 to 1 by default).
     *
     * The edge keeps the interpolated B-spline as its pcurve on the face, and
     * its 3D curve is built from that pcurve to a tolerance of 1e-7. With
     * `periodic: true` the curve closes from the last point back to the first,
     * so do not repeat the first point. `params` then takes one value more, the
     * parameter at which the curve is back at the first point.
     *
     * @param face - Face on whose surface the edge lies.
     * @param points2d - Points `{ u, v }` on the face, as {@link uvFromPoint}
     *   gives them: at least 2, or at least 3 when `periodic` is true. Each `u`
     *   and `v` must be finite.
     * @param options - Optional interpolation settings.
     * @param options.params - Parameter of each point: `points2d.length` values,
     *   or `points2d.length + 1` when `periodic`. Must be finite and strictly
     *   increasing. Defaults to uniform values from 0 to 1.
     * @param options.periodic - Close the curve back to the first point.
     *   Defaults to false.
     * @param options.tolerance - Smallest distance between two consecutive
     *   points, in (u, v) units. Closer points throw. It does not change the
     *   curve, which passes through each point. Defaults to 1e-9.
     * @returns A new edge handle, owned by the caller, with the interpolated
     *   B-spline as its pcurve on `face`.
     * @throws OcctError if `points2d`, `params` or `tolerance` is invalid,
     *   `face` is not a face, or the interpolation or 3D curve construction fails.
     * @example
     * ```ts
     * const bounds = kernel.uvBounds(face);
     * const cu = (bounds.uMin + bounds.uMax) / 2;
     * const cv = (bounds.vMin + bounds.vMax) / 2;
     * const ru = (bounds.uMax - bounds.uMin) / 4;
     * const rv = (bounds.vMax - bounds.vMin) / 4;
     * const points = Array.from({ length: 8 }, (_, i) => {
     *   const angle = (2 * Math.PI * i) / 8;
     *   return { u: cu + ru * Math.cos(angle), v: cv + rv * Math.sin(angle) };
     * });
     * // a closed loop on the face, kept as a pcurve on it
     * const ring = kernel.interpolateUVCurveOnSurface(face, points, { periodic: true });
     * ```
     */
    interpolateUVCurveOnSurface(
        face: ShapeHandle,
        points2d: Array<{ u: number; v: number }>,
        options: { params?: number[]; periodic?: boolean; tolerance?: number } = {},
    ): ShapeHandle {
        return wrap("interpolateUVCurveOnSurface", () => {
            if (!Array.isArray(points2d)) {
                throw new Error("interpolateUVCurveOnSurface: points2d must be an array");
            }
            if (options.periodic !== undefined && typeof options.periodic !== "boolean") {
                throw new Error("interpolateUVCurveOnSurface: periodic must be a boolean");
            }
            const periodic = options.periodic ?? false;
            if (options.params !== undefined && !Array.isArray(options.params)) {
                throw new Error("interpolateUVCurveOnSurface: params must be an array");
            }
            const tolerance = options.tolerance ?? 1e-9;
            if (!Number.isFinite(tolerance) || !(tolerance > 0)) {
                throw new Error(
                    `interpolateUVCurveOnSurface: tolerance must be a positive finite number, got ${tolerance}`,
                );
            }
            const n = points2d.length;
            const minPoints = periodic ? 3 : 2;
            if (n < minPoints) {
                throw new Error(
                    `interpolateUVCurveOnSurface: points2d needs at least ${minPoints} points, got ${n}`,
                );
            }
            const uvFlat: number[] = [];
            for (const point of points2d) {
                if (point === null || typeof point !== "object" || !Number.isFinite(point.u) || !Number.isFinite(point.v)) {
                    throw new Error("interpolateUVCurveOnSurface: points2d must hold finite u and v");
                }
                uvFlat.push(point.u, point.v);
            }
            const expected = periodic ? n + 1 : n;
            const params = options.params
                ?? Array.from({ length: expected }, (_, i) => i / (expected - 1));
            if (params.length !== expected) {
                throw new Error(
                    `interpolateUVCurveOnSurface: params must have ${expected} values, got ${params.length}`,
                );
            }
            for (let i = 0; i < params.length; i++) {
                const value = params[i]!;
                if (!Number.isFinite(value)) {
                    throw new Error("interpolateUVCurveOnSurface: params must be finite");
                }
                if (i > 0 && !(value > params[i - 1]!)) {
                    throw new Error("interpolateUVCurveOnSurface: params must be strictly increasing");
                }
            }
            return this.#withF64(uvFlat, (uvVec) =>
                this.#withF64(params, (parVec) =>
                    handle(this.#raw.interpolateUVCurveOnSurface(face, uvVec, parVec, periodic, tolerance)),
                ),
            );
        });
    }

    addHolesInFace(face: ShapeHandle, holeWires: ShapeHandle[]): ShapeHandle {
        return wrap("addHolesInFace", () => {
            return this.#withU32(holeWires, (vec) => handle(this.#raw.addHolesInFace(face, vec)));
        });
    }

    removeHolesFromFace(face: ShapeHandle, holeIndices: number[]): ShapeHandle {
        return wrap("removeHolesFromFace", () => {
            return this.#withI32(holeIndices, (vec) => handle(this.#raw.removeHolesFromFace(face, vec)));
        });
    }

    makeSolid(shell: ShapeHandle): ShapeHandle {
        return wrap("makeSolid", () => handle(this.#raw.makeSolid(shell)));
    }

    sew(shapes: ShapeHandle[], tolerance = 1e-6): ShapeHandle {
        return wrap("sew", () => {
            return this.#withU32(shapes, (vec) => handle(this.#raw.sew(vec, tolerance)));
        });
    }

    sewAndSolidify(faces: ShapeHandle[], tolerance = 1e-6): ShapeHandle {
        return wrap("sewAndSolidify", () => {
            return this.#withU32(faces, (vec) => handle(this.#raw.sewAndSolidify(vec, tolerance)));
        });
    }

    buildSolidFromFaces(faces: ShapeHandle[], tolerance = 1e-6): ShapeHandle {
        return wrap("buildSolidFromFaces", () => {
            return this.#withU32(faces, (vec) => handle(this.#raw.buildSolidFromFaces(vec, tolerance)));
        });
    }

    makeCompound(shapes: ShapeHandle[]): ShapeHandle {
        return wrap("makeCompound", () => {
            return this.#withU32(shapes, (vec) => handle(this.#raw.makeCompound(vec)));
        });
    }

    buildTriFace(a: Vec3, b: Vec3, c: Vec3): ShapeHandle {
        return wrap("buildTriFace", () =>
            handle(this.#raw.buildTriFace(a.x, a.y, a.z, b.x, b.y, b.z, c.x, c.y, c.z)),
        );
    }

    makeFaceOnSurface(face: ShapeHandle, wire: ShapeHandle): ShapeHandle {
        return wrap("makeFaceOnSurface", () => handle(this.#raw.makeFaceOnSurface(face, wire)));
    }

    makeNullShape(): ShapeHandle {
        return wrap("makeNullShape", () => handle(this.#raw.makeNullShape()));
    }

    // =======================================================================
    // Transforms
    // =======================================================================

    translate(shape: ShapeHandle, dx: number, dy: number, dz: number): ShapeHandle {
        return wrap("translate", () => handle(this.#raw.translate(shape, dx, dy, dz)));
    }

    /**
     * Translate along X so the chosen bounding-box anchor lands at `target`.
     * Returns a new shape; the input is left untouched.
     */
    alignX(shape: ShapeHandle, target = 0, anchor: AlignAnchor = "center"): ShapeHandle {
        return wrap("alignX", () => {
            const bb = this.getBoundingBox(shape);
            const cur = anchor === "min" ? bb.xmin : anchor === "max" ? bb.xmax : (bb.xmin + bb.xmax) / 2;
            return handle(this.#raw.translate(shape, target - cur, 0, 0));
        });
    }

    /** Translate along Y so the chosen bounding-box anchor lands at `target`. */
    alignY(shape: ShapeHandle, target = 0, anchor: AlignAnchor = "center"): ShapeHandle {
        return wrap("alignY", () => {
            const bb = this.getBoundingBox(shape);
            const cur = anchor === "min" ? bb.ymin : anchor === "max" ? bb.ymax : (bb.ymin + bb.ymax) / 2;
            return handle(this.#raw.translate(shape, 0, target - cur, 0));
        });
    }

    /** Translate along Z so the chosen bounding-box anchor lands at `target`. */
    alignZ(shape: ShapeHandle, target = 0, anchor: AlignAnchor = "center"): ShapeHandle {
        return wrap("alignZ", () => {
            const bb = this.getBoundingBox(shape);
            const cur = anchor === "min" ? bb.zmin : anchor === "max" ? bb.zmax : (bb.zmin + bb.zmax) / 2;
            return handle(this.#raw.translate(shape, 0, 0, target - cur));
        });
    }

    rotate(
        shape: ShapeHandle,
        axis: { point: Vec3; direction: Vec3 },
        angleRad: number,
    ): ShapeHandle {
        return wrap("rotate", () =>
            handle(this.#raw.rotate(
                shape,
                axis.point.x, axis.point.y, axis.point.z,
                axis.direction.x, axis.direction.y, axis.direction.z,
                angleRad,
            )),
        );
    }

    scale(shape: ShapeHandle, center: Vec3, factor: number): ShapeHandle {
        return wrap("scale", () =>
            handle(this.#raw.scale(shape, center.x, center.y, center.z, factor)),
        );
    }

    mirror(shape: ShapeHandle, point: Vec3, normal: Vec3): ShapeHandle {
        return wrap("mirror", () =>
            handle(this.#raw.mirror(shape, point.x, point.y, point.z, normal.x, normal.y, normal.z)),
        );
    }

    copy(shape: ShapeHandle): ShapeHandle {
        return wrap("copy", () => handle(this.#raw.copy(shape)));
    }

    /** Apply a 3x4 row-major affine transformation matrix (12 doubles: [r00,r01,r02,tx, r10,r11,r12,ty, r20,r21,r22,tz]). */
    transform(shape: ShapeHandle, matrix: number[]): ShapeHandle {
        return wrap("transform", () => {
            return this.#withF64(matrix, (vec) => handle(this.#raw.transform(shape, vec)));
        });
    }

    /**
     * Re-tag a shape with a `TopLoc_Location` from a 3x4 row-major affine matrix
     * (same 12-double layout as {@link transform}). Shares the underlying topology
     * instead of deep-copying it, so a pure move is O(1).
     */
    located(shape: ShapeHandle, matrix: number[]): ShapeHandle {
        return wrap("located", () => {
            return this.#withF64(matrix, (vec) => handle(this.#raw.located(shape, vec)));
        });
    }

    /**
     * Apply any 3x4 row-major matrix (12 doubles), non-uniform scale and shear
     * included. Faces and edges come back as B-spline or Bezier geometry, flat
     * faces and straight edges too.
     */
    generalTransform(shape: ShapeHandle, matrix: number[]): ShapeHandle {
        return wrap("generalTransform", () => {
            return this.#withF64(matrix, (vec) => handle(this.#raw.generalTransform(shape, vec)));
        });
    }

    linearPattern(shape: ShapeHandle, direction: Vec3, spacing: number, count: number): ShapeHandle {
        return wrap("linearPattern", () =>
            handle(this.#raw.linearPattern(shape, direction.x, direction.y, direction.z, spacing, count)),
        );
    }

    circularPattern(shape: ShapeHandle, center: Vec3, axis: Vec3, angle: number, count: number): ShapeHandle {
        return wrap("circularPattern", () =>
            handle(this.#raw.circularPattern(
                shape,
                center.x, center.y, center.z,
                axis.x, axis.y, axis.z,
                angle, count,
            )),
        );
    }

    /** Compose two 3x4 row-major transformation matrices. Returns a 12-element array. */
    composeTransform(m1: number[], m2: number[]): number[] {
        return wrap("composeTransform", () =>
            this.#withF64(m1, (v1) =>
                this.#withF64(m2, (v2) =>
                    this.#drainVector(this.#raw.composeTransform(v1, v2), Float64Array),
                ),
            ),
        );
    }

    // =======================================================================
    // Batch Operations
    // =======================================================================

    /** Translate multiple shapes by their respective offsets in a single WASM call. */
    translateBatch(shapes: ShapeHandle[], offsets: number[]): ShapeHandle[] {
        return wrap("translateBatch", () =>
            this.#withU32(shapes, (ids) =>
                this.#withF64(offsets, (off) =>
                    this.#vecToHandles(this.#raw.translateBatch(ids, off)),
                ),
            ),
        );
    }

    /**
     * Fuse, cut or intersect any number of arguments with any number of tools in
     * one boolean, with OCCT's glue, fuzzy and simplification options and face
     * history for the hashes given. With no options this matches `fuseAll` /
     * `cutAll` and the two-shape booleans.
     * @throws OcctError
     */
    booleanOp(
        op: BooleanOp,
        args: ShapeHandle[],
        tools: ShapeHandle[],
        options: BooleanOpOptions = {},
    ): EvolutionData {
        const {
            glue = BooleanGlue.Off,
            fuzzyValue = 0,
            simplifyAngularTolerance = 0,
            inputFaceHashes = [],
            hashUpperBound = 0,
        } = options;
        return wrap("booleanOp", () =>
            this.#withU32(args, (argIds) =>
                this.#withU32(tools, (toolIds) =>
                    this.#withI32(inputFaceHashes, (hashes) =>
                        this.#extractEvolution(
                            this.#raw.booleanOp(
                                op,
                                argIds,
                                toolIds,
                                glue,
                                fuzzyValue,
                                simplifyAngularTolerance,
                                hashes,
                                hashUpperBound,
                            ),
                        ),
                    ),
                ),
            ),
        );
    }

    /**
     * Chain boolean operations in a single WASM call. With no operations it
     * returns a new handle to `base`.
     */
    booleanPipeline(base: ShapeHandle, opCodes: BooleanOp[], tools: ShapeHandle[]): ShapeHandle {
        return wrap("booleanPipeline", () =>
            this.#withI32(opCodes, (ops) =>
                this.#withU32(tools, (ids) =>
                    handle(this.#raw.booleanPipeline(base, ops, ids)),
                ),
            ),
        );
    }

    /** Query multiple shapes in a single WASM call: bbox, volume, area, center of mass, type, validity. */
    queryBatch(shapes: ShapeHandle[]): ShapeQueryResult[] {
        return wrap("queryBatch", () =>
            this.#withU32(shapes, (ids) => {
                const arr = this.#drainVector(this.#raw.queryBatch(ids), Float64Array);
                const STRIDE = 14;
                const results: ShapeQueryResult[] = [];
                for (let i = 0; i < shapes.length; i++) {
                    const o = i * STRIDE;
                    results.push({
                        volume: arr[o]!,
                        area: arr[o + 1]!,
                        bbox: { xmin: arr[o + 2]!, ymin: arr[o + 3]!, zmin: arr[o + 4]!, xmax: arr[o + 5]!, ymax: arr[o + 6]!, zmax: arr[o + 7]! },
                        centerOfMass: { x: arr[o + 8]!, y: arr[o + 9]!, z: arr[o + 10]! },
                        shapeType: SHAPE_TYPES[arr[o + 11]!] ?? "shape",
                        isValid: arr[o + 12] === 1.0,
                    });
                }
                return results;
            }),
        );
    }

    /** Fillet multiple solids in a single WASM call. */
    filletBatch(ops: Array<{ solid: ShapeHandle; edges: ShapeHandle[]; radius: number }>): ShapeHandle[] {
        return wrap("filletBatch", () =>
            this.#withU32(ops.map((op) => op.solid), (solids) =>
                this.#withI32(ops.map((op) => op.edges.length), (edgeCounts) =>
                    this.#withU32(ops.flatMap((op) => op.edges), (flatEdges) =>
                        this.#withF64(ops.map((op) => op.radius), (radii) =>
                            this.#vecToHandles(
                                this.#raw.filletBatch(solids, edgeCounts, flatEdges, radii),
                            ),
                        ),
                    ),
                ),
            ),
        );
    }

    /** Apply 3x4 affine transforms to multiple shapes in a single WASM call. */
    transformBatch(shapes: ShapeHandle[], matrices: number[]): ShapeHandle[] {
        return wrap("transformBatch", () =>
            this.#withU32(shapes, (ids) =>
                this.#withF64(matrices, (mats) =>
                    this.#vecToHandles(this.#raw.transformBatch(ids, mats)),
                ),
            ),
        );
    }

    /** Rotate multiple shapes in a single WASM call. */
    rotateBatch(shapes: ShapeHandle[], params: number[]): ShapeHandle[] {
        return wrap("rotateBatch", () =>
            this.#withU32(shapes, (ids) =>
                this.#withF64(params, (p) =>
                    this.#vecToHandles(this.#raw.rotateBatch(ids, p)),
                ),
            ),
        );
    }

    /** Scale multiple shapes in a single WASM call. */
    scaleBatch(shapes: ShapeHandle[], params: number[]): ShapeHandle[] {
        return wrap("scaleBatch", () =>
            this.#withU32(shapes, (ids) =>
                this.#withF64(params, (p) =>
                    this.#vecToHandles(this.#raw.scaleBatch(ids, p)),
                ),
            ),
        );
    }

    /** Mirror multiple shapes in a single WASM call. */
    mirrorBatch(shapes: ShapeHandle[], params: number[]): ShapeHandle[] {
        return wrap("mirrorBatch", () =>
            this.#withU32(shapes, (ids) =>
                this.#withF64(params, (p) =>
                    this.#vecToHandles(this.#raw.mirrorBatch(ids, p)),
                ),
            ),
        );
    }

    // =======================================================================
    // Topology
    // =======================================================================

    getShapeType(shape: ShapeHandle): ShapeType {
        return wrap("getShapeType", () =>
            asEnum<ShapeType>(this.#raw.getShapeType(shape), SHAPE_TYPE_VALUES, "shape type"),
        );
    }

    /** True if the shape is a compound. */
    isCompound(shape: ShapeHandle): boolean { return this.getShapeType(shape) === "compound"; }

    /** True if the shape is a comp-solid. */
    isCompSolid(shape: ShapeHandle): boolean { return this.getShapeType(shape) === "compsolid"; }

    /** True if the shape is a solid. */
    isSolid(shape: ShapeHandle): boolean { return this.getShapeType(shape) === "solid"; }

    /** True if the shape is a shell. */
    isShell(shape: ShapeHandle): boolean { return this.getShapeType(shape) === "shell"; }

    /** True if the shape is a face. */
    isFace(shape: ShapeHandle): boolean { return this.getShapeType(shape) === "face"; }

    /** True if the shape is a wire. */
    isWire(shape: ShapeHandle): boolean { return this.getShapeType(shape) === "wire"; }

    /** True if the shape is an edge. */
    isEdge(shape: ShapeHandle): boolean { return this.getShapeType(shape) === "edge"; }

    /** True if the shape is a vertex. */
    isVertex(shape: ShapeHandle): boolean { return this.getShapeType(shape) === "vertex"; }

    getSubShapes(shape: ShapeHandle, type: SubShapeType): ShapeHandle[] {
        return wrap("getSubShapes", () => this.#vecToHandles(this.#raw.getSubShapes(shape, type)));
    }

    /** Count sub-shapes of a type without materialising a handle per sub-shape. */
    subShapeCount(shape: ShapeHandle, type: SubShapeType): number {
        return wrap("subShapeCount", () => this.#raw.subShapeCount(shape, type));
    }

    /**
     * Deduplicated hashes of a shape's sub-shapes, with no per-sub-shape handle
     * allocation. Use for hash-only paths (face-hash collection, tagging) that
     * would otherwise iterate {@link getSubShapes} handles just to release them.
     */
    subShapeHashes(shape: ShapeHandle, type: SubShapeType, hashUpperBound: number): number[] {
        return wrap("subShapeHashes", () =>
            this.#drainVector(this.#raw.subShapeHashes(shape, type, hashUpperBound), Int32Array),
        );
    }

    downcast(shape: ShapeHandle, targetType: SubShapeType): ShapeHandle {
        return wrap("downcast", () => handle(this.#raw.downcast(shape, targetType)));
    }

    distanceBetween(a: ShapeHandle, b: ShapeHandle): number {
        return wrap("distanceBetween", () => this.#raw.distanceBetween(a, b));
    }

    /**
     * The distance between two shapes, with a point on each shape that is this far from the other
     * point. Where more than one pair of points is closest, the result is one of them.
     */
    closestPoints(
        a: ShapeHandle,
        b: ShapeHandle,
    ): { distance: number; pointOnA: Vec3; pointOnB: Vec3 } {
        return wrap("closestPoints", () => {
            const r = this.#drainVector(this.#raw.closestPoints(a, b), Float64Array);
            return {
                distance: r[0]!,
                pointOnA: { x: r[1]!, y: r[2]!, z: r[3]! },
                pointOnB: { x: r[4]!, y: r[5]!, z: r[6]! },
            };
        });
    }

    isSame(a: ShapeHandle, b: ShapeHandle): boolean {
        return wrap("isSame", () => this.#raw.isSame(a, b));
    }

    isEqual(a: ShapeHandle, b: ShapeHandle): boolean {
        return wrap("isEqual", () => this.#raw.isEqual(a, b));
    }

    isNull(shape: ShapeHandle): boolean {
        return wrap("isNull", () => this.#raw.isNull(shape));
    }

    hashCode(shape: ShapeHandle, upperBound: number): number {
        return wrap("hashCode", () => this.#raw.hashCode(shape, upperBound));
    }

    shapeOrientation(shape: ShapeHandle): ShapeOrientation {
        return wrap("shapeOrientation", () =>
            asEnum<ShapeOrientation>(
                this.#raw.shapeOrientation(shape),
                SHAPE_ORIENTATION_VALUES,
                "shape orientation",
            ),
        );
    }

    sharedEdges(faceA: ShapeHandle, faceB: ShapeHandle): ShapeHandle[] {
        return wrap("sharedEdges", () => this.#vecToHandles(this.#raw.sharedEdges(faceA, faceB)));
    }

    adjacentFaces(shape: ShapeHandle, face: ShapeHandle): ShapeHandle[] {
        return wrap("adjacentFaces", () => this.#vecToHandles(this.#raw.adjacentFaces(shape, face)));
    }

    iterShapes(shape: ShapeHandle): ShapeHandle[] {
        return wrap("iterShapes", () => this.#vecToHandles(this.#raw.iterShapes(shape)));
    }

    /**
     * The edges of `wire` as `face` uses them, in boundary traversal order:
     * one handle per edge use, so an edge used twice (a seam edge) appears
     * twice.
     *
     * Orientation reflects the input wire's orientation, which is composed
     * into each edge; the face orientation affects branch traversal only, not
     * the orientation of the returned edges. A wire taken from
     * `getSubShapes(face, "wire")` already has the face's orientation composed
     * into it, so its edge handles then carry the orientation the face's
     * boundary uses. To check membership against the wire's edges, compare with
     * `getSubShapes(wire, "edge")`, which lists each distinct edge once. Edges
     * that are internal or external to the wire are left out.
     *
     * @param wire - Wire whose edge uses to walk.
     * @param face - Face the wire bounds; used for boundary traversal order.
     * @returns New edge handles, one per edge use, owned by the caller.
     * @throws OcctError if `wire` is not a wire, `face` is not a face, or the
     *   edges do not form one chain on the face, for example because the wire
     *   belongs to another face.
     * @example
     * ```ts
     * const wire = kernel.outerWire(face);
     * for (const edge of kernel.wireEdgesOnFace(wire, face)) {
     *   console.log(kernel.shapeOrientation(edge), kernel.getLength(edge));
     *   kernel.release(edge);
     * }
     * kernel.release(wire);
     * ```
     */
    wireEdgesOnFace(wire: ShapeHandle, face: ShapeHandle): ShapeHandle[] {
        return wrap("wireEdgesOnFace", () => this.#vecToHandles(this.#raw.wireEdgesOnFace(wire, face)));
    }

    /** Returns a flat array mapping edge hashes to face hashes. */
    edgeToFaceMap(shape: ShapeHandle, hashUpperBound: number): number[] {
        return wrap("edgeToFaceMap", () => {
            const vec = this.#raw.edgeToFaceMap(shape, hashUpperBound);
            return this.#drainVector(vec, Int32Array);
        });
    }

    /**
     * Where each of `part`'s sub-shapes of one type sits in `shape`, by position:
     * entry `i` is the index in `getSubShapes(shape, type)` of
     * `getSubShapes(part, type)[i]` (the one that {@link isSame} finds), or -1
     * where `shape` does not hold it. Unlike a hash, no two sub-shapes of a shape
     * share a position.
     *
     * One call maps a whole part, such as one solid of a boolean's result, into
     * the result, with no handle per sub-shape. A type includes `part` itself, so
     * `subShapesIndexed(shape, solid, "solid")[0]` is where one solid sits. Pass an
     * operation's input as `part` to find where the sub-shapes it left untouched
     * sit in its result. `shape` caches its sub-shape lists until it is released.
     */
    subShapesIndexed(shape: ShapeHandle, part: ShapeHandle, type: SubShapeType): number[] {
        return wrap("subShapesIndexed", () =>
            this.#drainVector(this.#raw.subShapesIndexed(shape, part, type), Int32Array),
        );
    }

    /**
     * Which of a shape's sub-shapes of `ancestorType` hold each of its sub-shapes
     * of `subType`, all by position (index in {@link getSubShapes} order), as
     * `TopExp::MapShapesAndAncestors` answers by shape. One call answers edge to
     * faces, vertex to edges, vertex to faces, or any pair where `ancestorType` holds
     * `subType`.
     *
     * Sub-shape `i`'s holders are `values` from `offsets[i]` up to
     * `offsets[i + 1]`, each once and ascending: a seam edge names its face once,
     * and a sub-shape that nothing of `ancestorType` holds, such as a free edge,
     * has none. {@link edgeToFaceMap} answers edge to faces by hash, which two
     * sub-shapes can share. `shape` keeps its index of sub-shapes, and the answer
     * with it, until it is released.
     *
     * @throws When `ancestorType` is not a kind that holds `subType`.
     */
    ancestorsIndexed(
        shape: ShapeHandle,
        subType: Exclude<SubShapeType, "compound">,
        ancestorType: Exclude<SubShapeType, "vertex">,
    ): IndexedAncestors {
        return wrap("ancestorsIndexed", () => {
            const vec = this.#raw.ancestorsIndexed(shape, subType, ancestorType);
            try {
                const size = vec.size();
                const ptr = vec.dataPtr();
                const flat = new Int32Array((this.#module.HEAPU32.buffer as ArrayBuffer).slice(ptr, ptr + size * 4));
                const count = flat[0]!;
                return { offsets: flat.subarray(1, count + 2), values: flat.subarray(count + 2) };
            } finally {
                vec.delete();
            }
        });
    }

    // =======================================================================
    // Tessellation
    // =======================================================================

    /** Tessellate a shape into a triangle mesh. Returns copied data (safe to keep). */
    tessellate(shape: ShapeHandle, options?: TessellateOptions): Mesh {
        return wrap("tessellate", () => {
            const linDefl = options?.linearDeflection ?? 0.1;
            const angDefl = options?.angularDeflection ?? 0.5;
            const raw = options?.relative
                ? this.#raw.tessellateRelative(shape, linDefl, angDefl)
                : this.#raw.tessellate(shape, linDefl, angDefl);
            return this.#extractMesh(raw);
        });
    }

    /**
     * Sample edges as polylines for wireframe rendering.
     *
     * Degenerate edges (sphere poles, cone apexes) are skipped. Pass a number
     * for the chord deflection, or a `WireframeOptions` to source the points
     * from the stored mesh polygons instead (see `WireframeSource`).
     */
    wireframe(shape: ShapeHandle, options: number | WireframeOptions = 0.1): EdgeData {
        return wrap("wireframe", () => {
            const opts = typeof options === "number" ? { deflection: options } : options;
            const deflection = opts.deflection ?? 0.1;
            const source = opts.source === "triangulation" ? 1 : 0;
            const raw = this.#raw.wireframe(shape, deflection, source);
            try {
                const points = new Float32Array(
                    this.#module.HEAPF32.buffer.slice(
                        raw.getPointsPtr(),
                        raw.getPointsPtr() + raw.pointCount * 4,
                    ),
                );
                const edgeCount = raw.edgeGroupCount / 3;
                const edgeGroups = new Int32Array(
                    this.#module.HEAP32.buffer.slice(
                        raw.getEdgeGroupsPtr(),
                        raw.getEdgeGroupsPtr() + raw.edgeGroupCount * 4,
                    ),
                );
                const edgeGroupsIndexed = new Int32Array(
                    this.#module.HEAP32.buffer.slice(
                        raw.getEdgeGroupsIndexedPtr(),
                        raw.getEdgeGroupsIndexedPtr() + raw.edgeGroupsIndexedCount * 4,
                    ),
                );
                return { points, edgeGroups, edgeGroupsIndexed, pointCount: raw.pointCount, edgeCount };
            } finally {
                raw.delete();
            }
        });
    }

    hasTriangulation(shape: ShapeHandle): boolean {
        return wrap("hasTriangulation", () => this.#raw.hasTriangulation(shape));
    }

    /** Tessellate with face group data (per-face triangle ranges + hashes). */
    meshShape(shape: ShapeHandle, options?: TessellateOptions): Mesh {
        return wrap("meshShape", () => {
            const linDefl = options?.linearDeflection ?? 0.1;
            const angDefl = options?.angularDeflection ?? 0.5;
            return this.#extractMeshWithFaceGroups(this.#raw.meshShape(shape, linDefl, angDefl));
        });
    }

    /** Tessellate multiple shapes in a single WASM call. */
    meshBatch(shapes: ShapeHandle[], options?: TessellateOptions): MeshBatchData {
        return wrap("meshBatch", () =>
            this.#withU32(shapes, (ids) => {
                const linDefl = options?.linearDeflection ?? 0.1;
                const angDefl = options?.angularDeflection ?? 0.5;
                const raw = this.#raw.meshBatch(ids, linDefl, angDefl);
                try {
                    const positions = new Float32Array(
                        this.#module.HEAPF32.buffer.slice(
                            raw.getPositionsPtr(),
                            raw.getPositionsPtr() + raw.positionCount * 4,
                        ),
                    );
                    const normals = new Float32Array(
                        this.#module.HEAPF32.buffer.slice(
                            raw.getNormalsPtr(),
                            raw.getNormalsPtr() + raw.normalCount * 4,
                        ),
                    );
                    const indices = new Uint32Array(
                        this.#module.HEAPU32.buffer.slice(
                            raw.getIndicesPtr(),
                            raw.getIndicesPtr() + raw.indexCount * 4,
                        ),
                    );
                    const shapeOffsets = new Int32Array(
                        this.#module.HEAP32.buffer.slice(
                            raw.getShapeOffsetsPtr(),
                            raw.getShapeOffsetsPtr() + raw.shapeCount * 4 * 4,
                        ),
                    );
                    return {
                        positions,
                        normals,
                        indices,
                        shapeOffsets,
                        shapeCount: raw.shapeCount,
                        vertexCount: raw.positionCount / 3,
                        triangleCount: raw.indexCount / 3,
                    };
                } finally {
                    raw.delete();
                }
            }),
        );
    }

    // =======================================================================
    // I/O
    // =======================================================================

    importStep(data: string | ArrayBuffer): ShapeHandle {
        return wrap("importStep", () => {
            const str = typeof data === "string" ? data : new TextDecoder().decode(data);
            return handle(this.#raw.importStep(str));
        });
    }

    /**
     * Export a shape as STEP text.
     *
     * @param options - `unit` picks the length unit the file is written in
     *     (default millimeters); the geometry is scaled to match. `schema`
     *     picks the application protocol (default AP214).
     */
    exportStep(shape: ShapeHandle, options?: StepExportOptions): string {
        const unit = options?.unit;
        const schema = options?.schema;
        return wrap("exportStep", () =>
            unit === undefined && schema === undefined
                ? this.#raw.exportStep(shape)
                : this.#raw.exportStepWithOptions(shape, unit ?? "", schema ?? ""),
        );
    }

    /**
     * Import an STL mesh. A string is ASCII STL; bytes may be binary or ASCII
     * STL and are passed through untouched (no text decoding).
     */
    importStl(data: string | ArrayBuffer | Uint8Array): ShapeHandle {
        return wrap("importStl", () => {
            if (typeof data === "string") return handle(this.#raw.importStl(data));
            const bytes = data instanceof Uint8Array ? data : new Uint8Array(data);
            return handle(this.#raw.importStlBinary(bytes));
        });
    }

    /**
     * Export STL. Binary STL (the default) comes back as bytes; pass
     * `ascii: true` for the text format as a string.
     */
    exportStl(shape: ShapeHandle, linearDeflection?: number, ascii?: false): Uint8Array;
    exportStl(shape: ShapeHandle, linearDeflection: number | undefined, ascii: true): string;
    exportStl(shape: ShapeHandle, linearDeflection: number | undefined, ascii: boolean): string | Uint8Array;
    exportStl(shape: ShapeHandle, linearDeflection = 0.1, ascii = false): string | Uint8Array {
        return wrap("exportStl", () =>
            ascii
                ? this.#raw.exportStl(shape, linearDeflection, true)
                : this.#raw.exportStlBinary(shape, linearDeflection),
        );
    }

    toBREP(shape: ShapeHandle): string {
        return wrap("toBREP", () => this.#raw.toBREP(shape));
    }

    fromBREP(data: string): ShapeHandle {
        return wrap("fromBREP", () => handle(this.#raw.fromBREP(data)));
    }

    /** Serialize a shape to binary BREP (smaller/faster than the text format). */
    toBREPBinary(shape: ShapeHandle): Uint8Array {
        return wrap("toBREPBinary", () => this.#raw.toBREPBinary(shape));
    }

    /** Load a shape from binary BREP produced by {@link toBREPBinary}. */
    fromBREPBinary(data: Uint8Array): ShapeHandle {
        return wrap("fromBREPBinary", () => handle(this.#raw.fromBREPBinary(data)));
    }

    cacheStep(stepData: string | ArrayBuffer): string {
        return wrap("cacheStep", () => {
            const shape = this.importStep(stepData);
            try {
                return this.toBREP(shape);
            } finally {
                this.release(shape);
            }
        });
    }

    loadCached(brep: string): ShapeHandle {
        return wrap("loadCached", () => this.fromBREP(brep));
    }

    // =======================================================================
    // Query / Measure
    // =======================================================================

    /**
     * Compute the axis-aligned bounding box of a shape.
     *
     * By default the box is precise: it reaches each surface's true extrema,
     * so the bounds are the same whether or not the shape has been
     * tessellated. (Loose bounds were the source of the uniform 1.2 mm shift
     * versus brepjs in occt-wasm 2.0.) On BSpline and Bezier faces, where
     * `BRepBndLib::AddOptimal`'s sampled search can stop short of an extreme,
     * each extreme is pinned down by subdividing the face's control net until
     * its convex hull can no longer exceed the best point found. That
     * extremum search is what costs time on curved geometry with no mesh: on a
     * filleted box the precise box takes about 100 times as long as the loose
     * one. On planar shapes both are fast.
     *
     * `{ precise: false }` switches to `BRepBndLib::Add`: analytic extents,
     * BSpline control hulls, plus the shape tolerance. The result always
     * contains the precise box, which makes it the right choice for culling
     * or scene fitting of unmeshed freeform geometry (fillets, lofts, STEP
     * imports).
     *
     * `{ useTriangulation: true }` bounds an existing triangulation instead,
     * in either mode. Far faster on a meshed shape, but only as tight as that
     * mesh: on a 2.0-deflection mesh it overshot a 26 mm extent by 1.8 mm, and
     * on a 0.1-deflection mesh by 0.16 mm. With no triangulation present it
     * changes nothing.
     */
    getBoundingBox(shape: ShapeHandle, options?: BoundingBoxOptions): BoundingBox;
    /** @deprecated Pass `{ useTriangulation }` instead. */
    getBoundingBox(shape: ShapeHandle, useTriangulation: boolean): BoundingBox;
    getBoundingBox(shape: ShapeHandle, options: boolean | BoundingBoxOptions = {}): BoundingBox {
        const { precise = true, useTriangulation = false } =
            typeof options === "boolean" ? { useTriangulation: options } : options;
        return wrap("getBoundingBox", () =>
            precise
                ? this.#raw.getBoundingBox(shape, useTriangulation)
                : this.#raw.getBoundingBoxLoose(shape, useTriangulation),
        );
    }

    /**
     * Volume of a solid (or the signed volume a closed shell encloses).
     *
     * Planar and other elementary faces are integrated exactly; BSpline,
     * Bezier, swept and offset faces, and faces trimmed by BSpline curves,
     * adaptively to a relative error near 1e-7. {@link OcctKernel.getSurfaceArea},
     * {@link OcctKernel.getCenterOfMass} and {@link OcctKernel.getInertia}
     * integrate the same way.
     */
    getVolume(shape: ShapeHandle): number {
        return wrap("getVolume", () => this.#raw.getVolume(shape));
    }

    getSurfaceArea(shape: ShapeHandle): number {
        return wrap("getSurfaceArea", () => this.#raw.getSurfaceArea(shape));
    }

    getLength(shape: ShapeHandle): number {
        return wrap("getLength", () => this.#raw.getLength(shape));
    }

    /**
     * The tolerance OCCT stores on a single vertex, edge or face, in model
     * units (mm): that shape's own `BRep_Tool::Tolerance`. It is not the
     * largest tolerance among its sub-shapes (`BRep_Tool::MaxTolerance` needs
     * a traversal and is not what this returns).
     *
     * Only vertices, edges and faces store a tolerance of their own; a wire,
     * shell, solid, compound or compsolid is rejected. OCCT never reports less
     * than `Precision::Confusion()` (1e-7 mm), also when the shape stores a
     * smaller value. A fresh shape usually has that value, and operations that
     * merge or approximate geometry can raise it.
     *
     * @param shape - Vertex, edge or face whose stored tolerance to read.
     * @returns The tolerance stored on that shape, in mm.
     * @throws OcctError if `shape` is not a vertex, edge or face.
     * @example
     * ```ts
     * for (const kind of ["vertex", "edge", "face"] as const) {
     *   for (const sub of kernel.getSubShapes(box, kind)) {
     *     console.log(kind, kernel.shapeTolerance(sub));
     *     kernel.release(sub);
     *   }
     * }
     * ```
     */
    shapeTolerance(shape: ShapeHandle): number {
        return wrap("shapeTolerance", () => this.#raw.shapeTolerance(shape));
    }

    getCenterOfMass(shape: ShapeHandle): Vec3 {
        return wrap("getCenterOfMass", () => {
            const v = this.#raw.getCenterOfMass(shape);
            return this.#vec3FromEmbind(v);
        });
    }

    /**
     * Whether OCCT flags `edge` as degenerated: its 3D curve
     * collapses to a point, as on the pole edges of a sphere or the apex of a
     * cone. This reads the flag stored on the edge (`BRep_Tool::Degenerated`);
     * it does not measure the edge's geometry.
     *
     * @param edge - Edge to query.
     * @returns `true` if the edge is flagged degenerated, `false` otherwise.
     * @throws OcctError if `edge` is not an edge.
     * @example
     * ```ts
     * for (const edge of kernel.getSubShapes(sphere, "edge")) {
     *   if (kernel.isDegenerate(edge)) {
     *     console.log("degenerate pole edge");
     *   }
     *   kernel.release(edge);
     * }
     * ```
     */
    isDegenerate(edge: ShapeHandle): boolean {
        return wrap("isDegenerate", () => this.#raw.isDegenerate(edge));
    }

    /**
     * Matrix of inertia about the center of mass, as a row-major 3×3 array
     * (length 9). Symmetric: `[1]==[3]`, `[2]==[6]`, `[5]==[7]`.
     */
    getInertia(shape: ShapeHandle): number[] {
        return wrap("getInertia", () =>
            Array.from(this.#drainVector(this.#raw.getInertia(shape), Float64Array)),
        );
    }

    /** True if `point` lies inside (or on the boundary of) a solid. */
    containsPoint(shape: ShapeHandle, point: Vec3, tolerance = 1e-7): boolean {
        return wrap("containsPoint", () =>
            this.#raw.containsPoint(shape, point.x, point.y, point.z, tolerance),
        );
    }

    /**
     * Where each ray first crosses a shape's faces, within `tolerance`, or
     * `null` where it crosses none. One face intersector is loaded for all the
     * rays, so many rays cost one set-up rather than one section of the shape
     * by a line edge each. A hit names its face by position among the shape's
     * faces, as {@link subShapesIndexed} counts them.
     */
    castRays(shape: ShapeHandle, rays: readonly Ray[], tolerance = 1e-7): (RayHit | null)[] {
        return wrap("castRays", () => {
            const flat = rays.flatMap((r) => [r.origin.x, r.origin.y, r.origin.z, r.direction.x, r.direction.y, r.direction.z]);
            const values = this.#withF64(flat, (vec) => this.#drainVector(this.#raw.castRays(shape, vec, tolerance), Float64Array));
            const hits: (RayHit | null)[] = [];
            for (let i = 0; i + 4 < values.length; i += 5) {
                const [distance = -1, x = 0, y = 0, z = 0, face = -1] = values.slice(i, i + 5);
                hits.push(face < 0 ? null : { distance, point: { x, y, z }, face });
            }
            return hits;
        });
    }

    /**
     * Surface (area-weighted) center of mass for a face. Equivalent to
     * `BRepGProp::SurfaceProperties(face, props).CentreOfMass()`.
     *
     * Use this for face fingerprinting and finder predicates rather than a
     * tessellation-based centroid — for non-planar faces (cylinders, holed
     * planes) the two diverge.
     */
    getSurfaceCenterOfMass(face: ShapeHandle): Vec3 {
        return wrap("getSurfaceCenterOfMass", () => {
            const v = this.#raw.getSurfaceCenterOfMass(face);
            return this.#vec3FromEmbind(v);
        });
    }

    getLinearCenterOfMass(shape: ShapeHandle): Vec3 {
        return wrap("getLinearCenterOfMass", () => {
            const v = this.#raw.getLinearCenterOfMass(shape);
            return this.#vec3FromEmbind(v);
        });
    }

    /**
     * The curvature of a face's surface at the parameters `(u, v)`, for
     * example the middle of {@link OcctKernel.uvBounds}. The signs follow the
     * normal of the surface: a sphere of radius r gives -1/r for both
     * principal curvatures.
     *
     * @throws OcctError if the curvature is not defined at `(u, v)`, as at
     *     the pole of a sphere.
     */
    surfaceCurvature(face: ShapeHandle, u: number, v: number): CurvatureData {
        return wrap("surfaceCurvature", () =>
            this.#curvatureDataFromEmbind(this.#raw.surfaceCurvature(face, u, v)),
        );
    }

    // =======================================================================
    // Surfaces
    // =======================================================================

    vertexPosition(vertex: ShapeHandle): Vec3 {
        return wrap("vertexPosition", () => {
            const v = this.#raw.vertexPosition(vertex);
            return this.#vec3FromEmbind(v);
        });
    }

    surfaceType(face: ShapeHandle): SurfaceKind {
        return wrap("surfaceType", () => this.#raw.surfaceType(face) as SurfaceKind);
    }

    /** Read the exact parameters of a face's surface. See {@link SurfaceData}. */
    surfaceData(face: ShapeHandle): SurfaceData {
        return wrap("surfaceData", () => {
            const raw = this.#raw.surfaceData(face);
            try {
                const p = this.#drainVector(raw.params, Float64Array);
                const vec3 = (i: number): Vec3 => ({ x: p[i]!, y: p[i + 1]!, z: p[i + 2]! });
                const frame: SurfaceFrame = {
                    location: vec3(0),
                    axis: vec3(3),
                    xDirection: vec3(6),
                    isDirect: raw.isDirect,
                };
                const bspline = raw.hasBSpline ? this.#extractNurbsSurface(raw.bspline) : undefined;
                switch (raw.kind) {
                    case "plane": {
                        const { axis: normal, ...rest } = frame;
                        return { kind: "plane", normal, ...rest };
                    }
                    case "cylinder":
                        return { kind: "cylinder", ...frame, radius: p[9]! };
                    case "cone":
                        return { kind: "cone", ...frame, refRadius: p[9]!, semiAngle: p[10]! };
                    case "sphere":
                        return { kind: "sphere", ...frame, radius: p[9]! };
                    case "torus":
                        return { kind: "torus", ...frame, majorRadius: p[9]!, minorRadius: p[10]! };
                    case "bspline":
                        return { kind: "bspline", bspline: bspline! };
                    default:
                        return {
                            kind: raw.kind as "bezier" | "revolution" | "extrusion" | "offset" | "other",
                            ...(bspline === undefined ? {} : { bspline }),
                        };
                }
            } finally {
                raw.delete();
            }
        });
    }

    surfaceNormal(face: ShapeHandle, u: number, v: number): Vec3 {
        return wrap("surfaceNormal", () => {
            const vec = this.#raw.surfaceNormal(face, u, v);
            return this.#vec3FromEmbind(vec);
        });
    }

    pointOnSurface(face: ShapeHandle, u: number, v: number): Vec3 {
        return wrap("pointOnSurface", () => {
            const vec = this.#raw.pointOnSurface(face, u, v);
            return this.#vec3FromEmbind(vec);
        });
    }

    outerWire(face: ShapeHandle): ShapeHandle {
        return wrap("outerWire", () => handle(this.#raw.outerWire(face)));
    }

    /**
     * Reverse a surface's U parametric direction (OCCT `Geom_Surface::UReverse`),
     * returning a new face proxy whose surface is the U-reversed original.
     * `pointOnSurface(result, u, v)` then evaluates the original surface at
     * `origSurface.UReversedParameter(u)` — for a full-period cylinder that is
     * `uFirst + uLast - u`.
     */
    reverseSurfaceU(face: ShapeHandle): ShapeHandle {
        return wrap("reverseSurfaceU", () => handle(this.#raw.reverseSurfaceU(face)));
    }

    uvBounds(face: ShapeHandle): UVBounds {
        return wrap("uvBounds", () =>
            this.#uvBoundsFromEmbind(this.#raw.uvBounds(face)),
        );
    }

    /** Project a 3D point onto a face, returning [u, v]. */
    uvFromPoint(face: ShapeHandle, point: Vec3): { u: number; v: number } {
        return wrap("uvFromPoint", () =>
            this.#vec2FromEmbind(this.#raw.uvFromPoint(face, point.x, point.y, point.z)),
        );
    }

    /**
     * Extract cylinder data from a cylindrical face.
     *
     * Returns `null` when the face's underlying surface is not a cylinder,
     * otherwise `{ radius, isDirect }` where `isDirect` mirrors
     * `gp_Cylinder::Direct()` (i.e. whether U and V form a right-handed pair).
     */
    getFaceCylinderData(face: ShapeHandle): { radius: number; isDirect: boolean } | null {
        return wrap("getFaceCylinderData", () => {
            const vec = this.#raw.getFaceCylinderData(face);
            try {
                if (vec.size() === 0) return null;
                return { radius: vec.get(0), isDirect: vec.get(1) !== 0 };
            } finally {
                vec.delete();
            }
        });
    }

    /** Project a 3D point onto a face, returning the closest point as Vec3. */
    projectPointOnFace(face: ShapeHandle, point: Vec3): Vec3 {
        return wrap("projectPointOnFace", () => {
            const vec = this.#raw.projectPointOnFace(face, point.x, point.y, point.z);
            return this.#vec3FromEmbind(vec);
        });
    }

    /**
     * Classify a UV point relative to a face boundary. With `tolerance`, the point
     * is also `"on"` when the surface at (`u`, `v`) is at most `tolerance` from an
     * edge of the face. This is a length in space, on each type of surface. The
     * seam of a closed surface is one of its edges, so a point near it is `"on"`.
     * @throws OcctError if `tolerance` is negative or not finite
     */
    classifyPointOnFace(face: ShapeHandle, u: number, v: number, tolerance?: number): PointClassification {
        return wrap("classifyPointOnFace", () =>
            asEnum<PointClassification>(
                tolerance === undefined
                    ? this.#raw.classifyPointOnFace(face, u, v)
                    : this.#raw.classifyPointOnFaceWithTolerance(face, u, v, tolerance),
                POINT_CLASSIFICATION_VALUES,
                "point classification",
            ),
        );
    }

    /**
     * Classify a point relative to a shape's solid interior
     * (BRepClass3d_SolidClassifier): `"in"`, `"on"` (boundary within
     * `tolerance`) or `"out"`.
     */
    classifyPoint(
        shape: ShapeHandle,
        point: Vec3,
        tolerance: number,
    ): PointClassification {
        return wrap("classifyPoint", () =>
            asEnum<PointClassification>(
                this.#raw.classifyPoint(shape, point.x, point.y, point.z, tolerance),
                POINT_CLASSIFICATION_VALUES,
                "point classification",
            ),
        );
    }

    /** Create a BSpline surface from a grid of control points. */
    bsplineSurface(controlPoints: Vec3[], rows: number, cols: number): ShapeHandle {
        return wrap("bsplineSurface", () => {
            const flat = this.#flattenPoints(controlPoints);
            try { return handle(this.#raw.bsplineSurface(flat, rows, cols)); }
            finally { flat.delete(); }
        });
    }

    /**
     * A face over a whole B-spline surface given exactly by its poles and
     * knots (rational when `weights` is given), where {@link bsplineSurface}
     * approximates a grid of points. `poles[i][j]` is the `i`-th pole along u
     * and the `j`-th along v.
     */
    nurbsSurface(data: NurbsSurfaceInput): ShapeHandle {
        return wrap("nurbsSurface", () => {
            const nbU = data.poles.length;
            const nbV = data.poles[0]?.length ?? 0;
            if (data.poles.some((row) => row.length !== nbV)) {
                throw new Error("every row of poles must have the same length");
            }
            if (data.weights !== undefined
                && (data.weights.length !== nbU || data.weights.some((row) => row.length !== nbV))) {
                throw new Error("weights must have one row per row of poles, each as long");
            }
            const layout = [
                data.degreeU, data.degreeV, nbU, nbV, data.periodicU ? 1 : 0, data.periodicV ? 1 : 0,
            ];
            const poles = this.#flattenPoints(data.poles.flat());
            try {
                return this.#withF64(data.weights?.flat() ?? [], (weights) =>
                    this.#withF64(data.knotsU, (knotsU) =>
                        this.#withF64(data.knotsV, (knotsV) =>
                            this.#withI32(data.multiplicitiesU, (multsU) =>
                                this.#withI32(data.multiplicitiesV, (multsV) =>
                                    this.#withI32(layout, (layoutVec) =>
                                        handle(
                                            this.#raw.nurbsSurface(
                                                poles, weights, knotsU, knotsV, multsU, multsV, layoutVec,
                                            ),
                                        ),
                                    ),
                                ),
                            ),
                        ),
                    ),
                );
            } finally {
                poles.delete();
            }
        });
    }

    // =======================================================================
    // Curves
    // =======================================================================

    curveType(edge: ShapeHandle): CurveKind {
        return wrap("curveType", () => this.#raw.curveType(edge) as CurveKind);
    }

    curvePointAtParam(edge: ShapeHandle, param: number): Vec3 {
        return wrap("curvePointAtParam", () => {
            const vec = this.#raw.curvePointAtParam(edge, param);
            return this.#vec3FromEmbind(vec);
        });
    }

    curveTangent(edge: ShapeHandle, param: number): Vec3 {
        return wrap("curveTangent", () => {
            const vec = this.#raw.curveTangent(edge, param);
            return this.#vec3FromEmbind(vec);
        });
    }

    /** Returns [firstParam, lastParam]. */
    curveParameters(edge: ShapeHandle): { first: number; last: number } {
        return wrap("curveParameters", () => {
            const { u: first, v: last } = this.#vec2FromEmbind(this.#raw.curveParameters(edge));
            return { first, last };
        });
    }

    curveIsClosed(edge: ShapeHandle): boolean {
        return wrap("curveIsClosed", () => this.#raw.curveIsClosed(edge));
    }

    curveIsPeriodic(edge: ShapeHandle): boolean {
        return wrap("curveIsPeriodic", () => this.#raw.curveIsPeriodic(edge));
    }

    curveLength(edge: ShapeHandle): number {
        return wrap("curveLength", () => this.#raw.curveLength(edge));
    }

    interpolatePoints(points: Vec3[], periodic = false): ShapeHandle {
        return wrap("interpolatePoints", () => {
            const flat = this.#flattenPoints(points);
            try { return handle(this.#raw.interpolatePoints(flat, periodic)); }
            finally { flat.delete(); }
        });
    }

    /**
     * Interpolate a cubic B-spline through the points with clamped start/end
     * tangent directions.
     */
    interpolatePointsWithTangents(
        points: Vec3[],
        startTangent: Vec3,
        endTangent: Vec3,
    ): ShapeHandle {
        return wrap("interpolatePointsWithTangents", () => {
            const flat = this.#flattenPoints(points);
            try {
                return handle(
                    this.#raw.interpolatePointsWithTangents(
                        flat,
                        startTangent.x, startTangent.y, startTangent.z,
                        endTangent.x, endTangent.y, endTangent.z,
                    ),
                );
            } finally {
                flat.delete();
            }
        });
    }

    /**
     * Closest point on an edge to `point`, with the curve tangent and parameter there. The closest
     * point can be an end of the edge.
     */
    projectPointOnEdge(
        edge: ShapeHandle,
        point: Vec3,
    ): { point: Vec3; tangent: Vec3; parameter: number } {
        return wrap("projectPointOnEdge", () => {
            const r = this.#drainVector(
                this.#raw.projectPointOnEdge(edge, point.x, point.y, point.z),
                Float64Array,
            );
            return {
                point: { x: r[0]!, y: r[1]!, z: r[2]! },
                tangent: { x: r[3]!, y: r[4]!, z: r[5]! },
                parameter: r[6]!,
            };
        });
    }

    /**
     * Create a B-spline edge near `points`. Pass a number to set the tolerance
     * alone. When no curve in the degree range is near enough to the points, the
     * result is a cubic through each point, so the degree can be 3 outside the
     * range, or 1 for two points. A curve that swings between the points also
     * gives a cubic. On a gap that is much longer than the one next to it, this
     * cubic stays near the straight line. A point that repeats the point before
     * it counts once.
     * @throws OcctError if a degree or a weight is out of range, or if a curve
     *     with `smoothing` swings between the points
     */
    approximatePoints(points: Vec3[], options: number | ApproximatePointsOptions = {}): ShapeHandle {
        const { tolerance = 1e-3, minDegree, maxDegree, smoothing } =
            typeof options === "object" && options !== null ? options : { tolerance: options };
        const hasOptions = [minDegree, maxDegree, smoothing].some((value) => value !== undefined);
        return wrap("approximatePoints", () => {
            const lowest = smoothing ? 1 : minDegree ?? Math.min(3, maxDegree ?? 3);
            const highest = maxDegree ?? Math.max(8, lowest);
            for (const degree of [lowest, highest]) {
                if (!Number.isInteger(degree)) {
                    throw new Error(`minDegree and maxDegree must be integers, got ${degree}`);
                }
            }
            // A degree crosses to wasm as an int32, so 2 ** 32 + 3 arrives as 3 and
            // passes the range check of the facade.
            if (smoothing) {
                if (highest < 6 || highest > 14) {
                    throw new Error(`with smoothing, maxDegree must be from 6 to 14, got ${highest}`);
                }
            } else if (lowest < 1 || lowest > highest || highest > 14) {
                throw new Error(
                    `the degrees must be 1 <= minDegree <= maxDegree <= 14, got ${lowest} and ${highest}`,
                );
            }
            const flat = this.#flattenPoints(points);
            try {
                if (!hasOptions) return handle(this.#raw.approximatePoints(flat, tolerance));
                return this.#withF64([...(smoothing ?? [])], (weights) =>
                    handle(this.#raw.approximatePointsWithOptions(
                        flat, tolerance, lowest, highest, weights,
                    )),
                );
            } finally {
                flat.delete();
            }
        });
    }

    getNurbsCurveData(edge: ShapeHandle): NurbsCurveData {
        return wrap("getNurbsCurveData", () => this.#extractNurbsCurve(this.#raw.getNurbsCurveData(edge)));
    }

    /** Read the exact parameters of an edge's curve. See {@link CurveData}. */
    curveData(edge: ShapeHandle): CurveData {
        return wrap("curveData", () => this.#decodeCurveData(this.#raw.curveData(edge)));
    }

    /**
     * Read the pcurve of `edge` on `face`: the edge's curve in the face's
     * (u, v) parameter plane, decoded to the same {@link CurveData} union that
     * {@link curveData} returns.
     *
     * The values are the 2D z = 0 encoding: every point, direction and axis
     * carries its 2D value in `x` and `y` with `z === 0`, a frame's handedness
     * sits in `axis.z` (`+1` or `-1`), and a B-spline's `poles` are `[u, v, 0]`
     * triples. `first` and `last` are the pcurve's parameter range, and `kind`
     * uses the names of {@link curveData}. A curve kind without exact
     * parameters (`bezier`, `offset`, `other`) carries its B-spline form in
     * `bspline` when OCCT can convert it.
     *
     * OCCT stores no pcurve on most planar faces, for example after a transform
     * or a STEP import. There the result is computed from the edge's 3D curve,
     * for an edge of that face. An edge with a stored pcurve does not have to
     * bound the face: an edge from {@link interpolateUVCurveOnSurface} works
     * before it is part of a face.
     *
     * A seam edge has two pcurves, one on each side of the closed surface, and
     * the orientation of the edge on the face picks one: {@link wireEdgesOnFace}
     * gives both uses. For every other edge the orientations do not change the
     * result.
     *
     * Evaluating the returned curve at a parameter gives a 2D point `(u, v)`
     * whose {@link pointOnSurface} value is the 3D point of the edge at that
     * parameter. A reversed edge runs from `last` to `first`.
     *
     * @param edge - Edge whose pcurve on `face` to read.
     * @param face - Face in whose parameter plane the pcurve is defined.
     * @returns The pcurve as a {@link CurveData} value in the 2D z = 0 encoding.
     * @throws OcctError if `edge` is not an edge, `face` is not a face, or the
     *   edge has no stored pcurve on the face and is not an edge of a planar face.
     * @example
     * ```ts
     * for (const face of kernel.getSubShapes(box, "face")) {
     *   for (const edge of kernel.getSubShapes(face, "edge")) {
     *     const pcurve = kernel.curveOnSurfaceData(edge, face);
     *     if (pcurve.kind === "line") {
     *       // point and direction live in the (u, v) plane: z is always 0
     *       console.log(pcurve.point.x, pcurve.point.y, pcurve.direction.x, pcurve.direction.y);
     *     }
     *     kernel.release(edge);
     *   }
     *   kernel.release(face);
     * }
     * ```
     */
    curveOnSurfaceData(edge: ShapeHandle, face: ShapeHandle): CurveData {
        return wrap("curveOnSurfaceData", () => this.#decodeCurveData(this.#raw.curveOnSurfaceData(edge, face)));
    }

    curveDegreeElevate(edge: ShapeHandle, elevateBy: number): ShapeHandle {
        return wrap("curveDegreeElevate", () => handle(this.#raw.curveDegreeElevate(edge, elevateBy)));
    }

    curveKnotInsert(edge: ShapeHandle, knot: number, times: number): ShapeHandle {
        return wrap("curveKnotInsert", () => handle(this.#raw.curveKnotInsert(edge, knot, times)));
    }

    curveKnotRemove(edge: ShapeHandle, knot: number, tolerance: number): ShapeHandle {
        return wrap("curveKnotRemove", () => handle(this.#raw.curveKnotRemove(edge, knot, tolerance)));
    }

    curveSplit(edge: ShapeHandle, param: number): [ShapeHandle, ShapeHandle] {
        return wrap("curveSplit", () => {
            const parts = this.#vecToHandles(this.#raw.curveSplit(edge, param));
            if (parts.length !== 2) {
                throw new Error(`curveSplit: expected 2 edges, got ${parts.length}`);
            }
            return [parts[0]!, parts[1]!];
        });
    }

    /**
     * Set the multiplicity of one interior knot. A higher multiplicity keeps the
     * curve shape. A lower one (0 removes the knot) is applied only when the
     * curve shape stays the same; otherwise the call throws. The result keeps
     * the input edge's parameter range and orientation.
     * @param edge - the bspline or bezier edge to modify.
     * @param knotIndex - 1-based knot index. On a non-periodic curve it must name an interior knot.
     * @param multiplicity - target multiplicity, 0 to the curve degree.
     * @throws OcctError if the edge is not a BSpline or Bezier, knotIndex is out of range or names an end knot,
     *   multiplicity is out of range, or lowering it would change the curve shape.
     */
    curveKnotSetMultiplicity(edge: ShapeHandle, knotIndex: number, multiplicity: number): ShapeHandle {
        return wrap("curveKnotSetMultiplicity", () => handle(this.#raw.curveKnotSetMultiplicity(edge, knotIndex, multiplicity)));
    }

    /**
     * Reduce the degree of a bspline to `targetDegree` using approximation.
     * The result is an approximation: its deviation from the original curve
     * stays within `tolerance`, or the call throws. Segments meet with C0
     * continuity only. Only the input edge's parameter range is approximated,
     * and the result keeps the edge's orientation.
     * @param edge - the bspline or bezier edge to reduce.
     * @param targetDegree - target degree (must be >= 1 and < current degree).
     * @param tolerance - maximum allowed deviation from the original curve (positive, finite).
     * @throws OcctError if the edge is not a BSpline or Bezier, targetDegree or tolerance is invalid,
     *   or the approximation fails.
     */
    curveDegreeReduce(edge: ShapeHandle, targetDegree: number, tolerance: number): ShapeHandle {
        return wrap("curveDegreeReduce", () => handle(this.#raw.curveDegreeReduce(edge, targetDegree, tolerance)));
    }

    liftCurve2dToPlane(
        points2d: Array<{ x: number; y: number }>,
        planeOrigin: Vec3,
        planeZ: Vec3,
        planeX: Vec3,
    ): ShapeHandle {
        return wrap("liftCurve2dToPlane", () => {
            const flatArr = new Float64Array(points2d.length * 2);
            let j = 0;
            for (const p of points2d) {
                flatArr[j++] = p.x;
                flatArr[j++] = p.y;
            }
            return this.#withF64(flatArr, (flat) =>
                handle(this.#raw.liftCurve2dToPlane(
                    flat,
                    planeOrigin.x, planeOrigin.y, planeOrigin.z,
                    planeZ.x, planeZ.y, planeZ.z,
                    planeX.x, planeX.y, planeX.z,
                )),
            );
        });
    }

    // =======================================================================
    // Projection (HLR)
    // =======================================================================

    /**
     * Hidden-line removal (HLRBRep) of `shape` as seen by a camera on the
     * `viewDirection` side of `viewOrigin`: `viewDirection` is the view-plane
     * normal pointing from the scene toward the viewer, `xAxis` is screen-right
     * (OCCT picks one when omitted). The returned edges lie in that plane, with
     * x along `xAxis`, y along `viewDirection × xAxis` and z = 0. Edges the
     * shape occludes from that camera land in the `hidden*` compounds.
     * @throws OcctError */
    projectEdges(
        shape: ShapeHandle,
        viewOrigin: Vec3,
        viewDirection: Vec3,
        xAxis?: Vec3,
    ): ProjectionData {
        return wrap("projectEdges", () => {
            const hasXAxis = xAxis !== undefined;
            const xx = xAxis?.x ?? 0;
            const xy = xAxis?.y ?? 0;
            const xz = xAxis?.z ?? 0;
            const raw = this.#raw.projectEdges(
                shape,
                viewOrigin.x, viewOrigin.y, viewOrigin.z,
                viewDirection.x, viewDirection.y, viewDirection.z,
                xx, xy, xz,
                hasXAxis,
            );
            return {
                visibleOutline: handle(raw.visibleOutline),
                visibleSmooth: handle(raw.visibleSmooth),
                visibleSharp: handle(raw.visibleSharp),
                hiddenOutline: handle(raw.hiddenOutline),
                hiddenSmooth: handle(raw.hiddenSmooth),
                hiddenSharp: handle(raw.hiddenSharp),
            };
        });
    }

    /**
     * Render a single named view of a shape to a standalone SVG string via
     * hidden-line removal. Visible edges are solid, hidden edges dashed.
     */
    toSVG(shape: ShapeHandle, view: ViewName = "front", options: SvgViewOptions = {}): string {
        return wrap("toSVG", () => renderShapeSVGImpl(this, shape, view, options));
    }

    /**
     * Render a multiview grid (default Front / Top / Right / Iso) of a shape to
     * a single SVG string, with per-view gnomons and an overall size annotation.
     * Aimed at giving an automated agent a readable picture of the geometry.
     */
    toMultiviewSVG(shape: ShapeHandle, options: MultiviewSvgOptions = {}): string {
        return wrap("toMultiviewSVG", () => renderMultiviewSVGImpl(this, shape, options));
    }

    /**
     * The same drawing as {@link toSVG}, rasterised to PNG bytes. Async
     * because the encoder compresses through the platform's
     * CompressionStream.
     */
    toPNG(shape: ShapeHandle, view: ViewName = "front", options: PngViewOptions = {}): Promise<Uint8Array> {
        return wrapAsync("toPNG", () => renderShapePNGImpl(this, shape, view, options));
    }

    /**
     * The same drawing as {@link toMultiviewSVG}, rasterised to PNG bytes.
     * For consumers that cannot render SVG -- image viewers, READMEs, and
     * vision models that take raster input only.
     */
    toMultiviewPNG(shape: ShapeHandle, options: MultiviewPngOptions = {}): Promise<Uint8Array> {
        return wrapAsync("toMultiviewPNG", () => renderMultiviewPNGImpl(this, shape, options));
    }

    // =======================================================================
    // Modifiers
    // =======================================================================

    /**
     * Thicken a face/shell into a solid, or grow a solid uniformly (a negative
     * thickness shrinks it). A compound around one shape thickens as that
     * shape. Throws if the result holds no shape. On a solid, it throws under
     * the same conditions as {@link OcctKernel.offset}, with a negative
     * thickness as the inward offset.
     *
     * @param tolerance - OCCT precision for the offset reconstruction. Use
     *     `1e-6` for precise thickening (matches brepjs default); `1e-3` is a
     *     coarser legacy value.
     */
    thicken(shape: ShapeHandle, thickness: number, tolerance: number): ShapeHandle {
        return wrap("thicken", () => handle(this.#raw.thicken(shape, thickness, tolerance)));
    }

    /**
     * Remove complete features such as holes, bosses, chamfers, or fillets and
     * heal the surrounding faces. Arbitrary isolated faces are not guaranteed
     * to be removable.
     *
     * @param tolerance - Additional fuzzy tolerance used while reconstructing
     *     the surrounding geometry. Pass `0` to use OCCT's defaults.
     */
    defeature(shape: ShapeHandle, faces: ShapeHandle[], tolerance: number): ShapeHandle {
        return wrap("defeature", () => {
            return this.#withU32(faces, (vec) => handle(this.#raw.defeature(shape, vec, tolerance)));
        });
    }

    reverseShape(shape: ShapeHandle): ShapeHandle {
        return wrap("reverseShape", () => handle(this.#raw.reverseShape(shape)));
    }

    simplify(shape: ShapeHandle): ShapeHandle {
        return wrap("simplify", () => handle(this.#raw.simplify(shape)));
    }

    filletVariable(solid: ShapeHandle, edge: ShapeHandle, startRadius: number, endRadius: number): ShapeHandle {
        return wrap("filletVariable", () => handle(this.#raw.filletVariable(solid, edge, startRadius, endRadius)));
    }

    /**
     * Offset a 2D wire. An inward offset that is larger than the contour can
     * hold gives an empty compound, with no wire in it.
     */
    offsetWire2D(wire: ShapeHandle, offset: number, joinType: JoinType = JoinType.Arc): ShapeHandle {
        return wrap("offsetWire2D", () => handle(this.#raw.offsetWire2D(wire, offset, rawJoinCode(joinType))));
    }

    // =======================================================================
    // Evolution (operations with shape history)
    // =======================================================================

    /** {@link OcctKernel.extrude}, reporting each profile edge's wall and the two caps. */
    extrudeWithHistory(shape: ShapeHandle, dx: number, dy: number, dz: number, inputFaceHashes: number[], hashUpperBound: number): EvolutionData {
        return wrap("extrudeWithHistory", () => {
            return this.#withI32(inputFaceHashes, (hashes) => this.#extractEvolution(this.#raw.extrudeWithHistory(shape, dx, dy, dz, hashes, hashUpperBound)));
        });
    }

    /**
     * {@link OcctKernel.revolve}, reporting each profile edge's face and the two
     * caps. A full revolve has no caps.
     */
    revolveWithHistory(
        shape: ShapeHandle,
        axis: { point: Vec3; direction: Vec3 },
        angleRad: number,
        inputFaceHashes: number[],
        hashUpperBound: number,
    ): EvolutionData {
        return wrap("revolveWithHistory", () =>
            this.#withI32(inputFaceHashes, (hashes) =>
                this.#extractEvolution(this.#raw.revolveWithHistory(
                    shape,
                    axis.point.x, axis.point.y, axis.point.z,
                    axis.direction.x, axis.direction.y, axis.direction.z,
                    angleRad,
                    hashes,
                    hashUpperBound,
                )),
            ),
        );
    }

    /**
     * {@link OcctKernel.pipe}, reporting each profile edge's faces, the two caps
     * of a face profile on an open spine, and in `spineGenerated` the face for
     * each spine edge and profile edge.
     */
    pipeWithHistory(profile: ShapeHandle, spine: ShapeHandle, inputFaceHashes: number[], hashUpperBound: number): EvolutionData {
        return wrap("pipeWithHistory", () => {
            return this.#withI32(inputFaceHashes, (hashes) => this.#extractEvolution(this.#raw.pipeWithHistory(profile, spine, hashes, hashUpperBound)));
        });
    }

    /**
     * {@link OcctKernel.sweepFull}, reporting each profile edge's faces, the two
     * caps, and in `spineGenerated` the faces for each spine edge and profile
     * edge. The options cover every other sweep too: mind that
     * {@link OcctKernel.sweepPipeShell} defaults to a round-corner transition,
     * where these default to {@link TransitionMode.Transformed}.
     */
    sweepWithHistory(
        profile: ShapeHandle,
        spine: ShapeHandle,
        inputFaceHashes: number[],
        hashUpperBound: number,
        options: SweepFullOptions = {},
    ): EvolutionData {
        const up = options.up ?? { x: 0, y: 0, z: 1 };
        const law = options.law ?? SweepLaw.None;
        if (law !== SweepLaw.None && options.lawLength === undefined) {
            throw new Error("sweepWithHistory: lawLength is required when a law is set");
        }
        const packed = [
            options.mode ?? SweepMode.Fixed,
            up.x,
            up.y,
            up.z,
            options.curvilinearEquivalence ? 1 : 0,
            options.guideContact ?? SweepContact.None,
            options.transitionMode ?? TransitionMode.Transformed,
            options.withContact ? 1 : 0,
            options.withCorrection ? 1 : 0,
            options.tol3d ?? 0,
            options.boundTol ?? 0,
            options.tolAngular ?? 0,
            options.maxDegree ?? 0,
            options.maxSegments ?? 0,
            law,
            options.lawLength ?? 0,
            options.lawEndFactor ?? 1,
        ];
        return wrap("sweepWithHistory", () =>
            this.#withF64(packed, (packedVec) =>
                this.#withI32(inputFaceHashes, (hashes) =>
                    this.#extractEvolution(this.#raw.sweepWithHistory(
                        profile,
                        spine,
                        options.auxSpine ?? 0,
                        options.support ?? 0,
                        packedVec,
                        hashes,
                        hashUpperBound,
                    )),
                ),
            ),
        );
    }

    /**
     * {@link OcctKernel.loft}, reporting the faces of every section's edges and
     * the two caps. `vertices` starts or ends the loft at a point, as
     * {@link OcctKernel.loftWithVertices} does.
     */
    loftWithHistory(
        wires: ShapeHandle[],
        isSolid: boolean,
        ruled: boolean,
        inputFaceHashes: number[],
        hashUpperBound: number,
        vertices: { start?: ShapeHandle; end?: ShapeHandle } = {},
    ): EvolutionData {
        return wrap("loftWithHistory", () =>
            this.#withU32(wires, (wireVec) =>
                this.#withI32(inputFaceHashes, (hashes) =>
                    this.#extractEvolution(this.#raw.loftWithHistory(
                        wireVec,
                        isSolid,
                        ruled,
                        vertices.start ?? 0,
                        vertices.end ?? 0,
                        hashes,
                        hashUpperBound,
                    )),
                ),
            ),
        );
    }

    /** {@link OcctKernel.unifySameDomain}, reporting the merged face or edge each input became. */
    unifySameDomainWithHistory(shape: ShapeHandle, inputFaceHashes: number[], hashUpperBound: number): EvolutionData {
        return wrap("unifySameDomainWithHistory", () => {
            return this.#withI32(inputFaceHashes, (hashes) => this.#extractEvolution(this.#raw.unifySameDomainWithHistory(shape, hashes, hashUpperBound)));
        });
    }

    /** {@link OcctKernel.transform}, reporting history as the other transforms do. */
    transformWithHistory(shape: ShapeHandle, matrix: number[], inputFaceHashes: number[], hashUpperBound: number): EvolutionData {
        return wrap("transformWithHistory", () =>
            this.#withF64(matrix, (matrixVec) =>
                this.#withI32(inputFaceHashes, (hashes) =>
                    this.#extractEvolution(this.#raw.transformWithHistory(shape, matrixVec, hashes, hashUpperBound)),
                ),
            ),
        );
    }

    translateWithHistory(shape: ShapeHandle, dx: number, dy: number, dz: number, inputFaceHashes: number[], hashUpperBound: number): EvolutionData {
        return wrap("translateWithHistory", () => {
            return this.#withI32(inputFaceHashes, (hashes) => this.#extractEvolution(this.#raw.translateWithHistory(shape, dx, dy, dz, hashes, hashUpperBound)));
        });
    }

    fuseWithHistory(a: ShapeHandle, b: ShapeHandle, inputFaceHashes: number[], hashUpperBound: number): EvolutionData {
        return wrap("fuseWithHistory", () => {
            return this.#withI32(inputFaceHashes, (hashes) => this.#extractEvolution(this.#raw.fuseWithHistory(a, b, hashes, hashUpperBound)));
        });
    }

    cutWithHistory(a: ShapeHandle, b: ShapeHandle, inputFaceHashes: number[], hashUpperBound: number): EvolutionData {
        return wrap("cutWithHistory", () => {
            return this.#withI32(inputFaceHashes, (hashes) => this.#extractEvolution(this.#raw.cutWithHistory(a, b, hashes, hashUpperBound)));
        });
    }

    /** {@link OcctKernel.fillet} with face history. `radius` works as it does there. */
    filletWithHistory(
        solid: ShapeHandle,
        edges: ShapeHandle[],
        radius: FilletRadius | readonly FilletRadius[],
        inputFaceHashes: number[],
        hashUpperBound: number,
    ): EvolutionData {
        return wrap("filletWithHistory", () =>
            this.#withU32(edges, (edgeVec) =>
                this.#withI32(inputFaceHashes, (hashes) => {
                    if (typeof radius === "number") {
                        return this.#extractEvolution(
                            this.#raw.filletWithHistory(solid, edgeVec, radius, hashes, hashUpperBound),
                        );
                    }
                    const { start, end } = filletRadiusArrays(edges.length, radius);
                    return this.#withF64(start, (startVec) =>
                        this.#withF64(end, (endVec) =>
                            this.#extractEvolution(
                                this.#raw.filletRadiiWithHistory(solid, edgeVec, startVec, endVec, hashes, hashUpperBound),
                            ),
                        ),
                    );
                }),
            ),
        );
    }

    rotateWithHistory(
        shape: ShapeHandle,
        axis: { point: Vec3; direction: Vec3 },
        angleRad: number,
        inputFaceHashes: number[],
        hashUpperBound: number,
    ): EvolutionData {
        return wrap("rotateWithHistory", () =>
            this.#withI32(inputFaceHashes, (hashes) =>
                this.#extractEvolution(this.#raw.rotateWithHistory(
                    shape,
                    axis.point.x, axis.point.y, axis.point.z,
                    axis.direction.x, axis.direction.y, axis.direction.z,
                    angleRad, hashes, hashUpperBound,
                )),
            ),
        );
    }

    mirrorWithHistory(shape: ShapeHandle, point: Vec3, normal: Vec3, inputFaceHashes: number[], hashUpperBound: number): EvolutionData {
        return wrap("mirrorWithHistory", () =>
            this.#withI32(inputFaceHashes, (hashes) =>
                this.#extractEvolution(this.#raw.mirrorWithHistory(
                    shape, point.x, point.y, point.z, normal.x, normal.y, normal.z,
                    hashes, hashUpperBound,
                )),
            ),
        );
    }

    scaleWithHistory(shape: ShapeHandle, center: Vec3, factor: number, inputFaceHashes: number[], hashUpperBound: number): EvolutionData {
        return wrap("scaleWithHistory", () =>
            this.#withI32(inputFaceHashes, (hashes) =>
                this.#extractEvolution(this.#raw.scaleWithHistory(
                    shape, center.x, center.y, center.z, factor, hashes, hashUpperBound,
                )),
            ),
        );
    }

    intersectWithHistory(a: ShapeHandle, b: ShapeHandle, inputFaceHashes: number[], hashUpperBound: number): EvolutionData {
        return wrap("intersectWithHistory", () => {
            return this.#withI32(inputFaceHashes, (hashes) => this.#extractEvolution(this.#raw.intersectWithHistory(a, b, hashes, hashUpperBound)));
        });
    }

    /** {@link OcctKernel.chamfer} with face history. `distance` works as it does there. */
    chamferWithHistory(
        solid: ShapeHandle,
        edges: ShapeHandle[],
        distance: ChamferDistance | readonly ChamferDistance[],
        inputFaceHashes: number[],
        hashUpperBound: number,
    ): EvolutionData {
        return wrap("chamferWithHistory", () =>
            this.#withU32(edges, (edgeVec) =>
                this.#withI32(inputFaceHashes, (hashes) => {
                    if (typeof distance === "number") {
                        return this.#extractEvolution(
                            this.#raw.chamferWithHistory(solid, edgeVec, distance, hashes, hashUpperBound),
                        );
                    }
                    const { distances1, distances2, faces } = chamferArrays(edges.length, distance);
                    return this.#withF64(distances1, (d1) =>
                        this.#withF64(distances2, (d2) =>
                            this.#withU32(faces, (faceVec) =>
                                this.#extractEvolution(
                                    this.#raw.chamferDistancesWithHistory(solid, edgeVec, d1, d2, faceVec, hashes, hashUpperBound),
                                ),
                            ),
                        ),
                    );
                }),
            ),
        );
    }

    /**
     * {@link OcctKernel.chamferDistAngle} with face history. `distance`,
     * `angleDeg` and `referenceFaces` work as they do there.
     */
    chamferDistAngleWithHistory(
        solid: ShapeHandle,
        edges: ShapeHandle[],
        distance: number | readonly number[],
        angleDeg: number | readonly number[],
        inputFaceHashes: number[],
        hashUpperBound: number,
        referenceFaces?: readonly ShapeHandle[],
    ): EvolutionData {
        return wrap("chamferDistAngleWithHistory", () =>
            this.#withU32(edges, (edgeVec) =>
                this.#withF64(perItem(edges.length, distance), (d) =>
                    this.#withF64(perItem(edges.length, angleDeg), (a) =>
                        this.#withU32(referenceFaces ? [...referenceFaces] : [], (faceVec) =>
                            this.#withI32(inputFaceHashes, (hashes) =>
                                this.#extractEvolution(
                                    this.#raw.chamferDistAnglesWithHistory(solid, edgeVec, d, a, faceVec, hashes, hashUpperBound),
                                ),
                            ),
                        ),
                    ),
                ),
            ),
        );
    }

    /** {@link OcctKernel.draft} with face history. */
    draftWithHistory(
        shape: ShapeHandle,
        faces: ShapeHandle | readonly ShapeHandle[],
        angleRad: number | readonly number[],
        direction: Vec3,
        inputFaceHashes: number[],
        hashUpperBound: number,
        neutralPlane: NeutralPlane = DEFAULT_NEUTRAL_PLANE,
    ): EvolutionData {
        return wrap("draftWithHistory", () => {
            const faceList: ShapeHandle[] = Array.isArray(faces) ? [...(faces as readonly ShapeHandle[])] : [faces as ShapeHandle];
            const { origin, normal } = neutralPlane;
            return this.#withU32(faceList, (faceVec) =>
                this.#withF64(perItem(faceList.length, angleRad), (angleVec) =>
                    this.#withI32(inputFaceHashes, (hashes) =>
                        this.#extractEvolution(this.#raw.draftFacesWithHistory(
                            shape, faceVec, angleVec,
                            direction.x, direction.y, direction.z,
                            origin.x, origin.y, origin.z,
                            normal.x, normal.y, normal.z,
                            hashes, hashUpperBound,
                        )),
                    ),
                ),
            );
        });
    }

    /**
     * {@link OcctKernel.shell} with face history. `joinType` behaves as it does there.
     * An outward shell that OCCT cannot build throws, because the fallback has no history.
     */
    shellWithHistory(solid: ShapeHandle, faces: ShapeHandle[], thickness: number, tolerance: number, inputFaceHashes: number[], hashUpperBound: number,
                     joinType: JoinType.Arc | JoinType.Intersection = JoinType.Arc): EvolutionData {
        return wrap("shellWithHistory", () =>
            this.#withU32(faces, (faceVec) =>
                this.#withI32(inputFaceHashes, (hashes) =>
                    this.#extractEvolution(joinType === JoinType.Arc
                        ? this.#raw.shellWithHistory(solid, faceVec, thickness, tolerance, hashes, hashUpperBound)
                        : this.#raw.shellWithHistoryAndJoin(solid, faceVec, thickness, tolerance, hashes, hashUpperBound, solidJoinCode(joinType)),
                    ),
                ),
            ),
        );
    }

    /** {@link OcctKernel.offset} with face history. `joinType` behaves as it does there. */
    offsetWithHistory(solid: ShapeHandle, distance: number, tolerance: number, inputFaceHashes: number[], hashUpperBound: number,
                      joinType: JoinType.Arc | JoinType.Intersection = JoinType.Arc): EvolutionData {
        return wrap("offsetWithHistory", () => {
            return this.#withI32(inputFaceHashes, (hashes) => this.#extractEvolution(joinType === JoinType.Arc
                ? this.#raw.offsetWithHistory(solid, distance, tolerance, hashes, hashUpperBound)
                : this.#raw.offsetWithHistoryAndJoin(solid, distance, tolerance, hashes, hashUpperBound, solidJoinCode(joinType))));
        });
    }

    /**
     * {@link OcctKernel.offsetFaces} with face history. Each face of the solid
     * is reported as generating its face of the result, as
     * {@link OcctKernel.offsetWithHistory} reports it. When no face moves, the
     * history is empty.
     */
    offsetFacesWithHistory(
        solid: ShapeHandle,
        faces: ShapeHandle | readonly ShapeHandle[],
        distance: number | readonly number[],
        tolerance: number,
        inputFaceHashes: number[],
        hashUpperBound: number,
        options: OffsetFacesOptions = {},
    ): EvolutionData {
        return wrap("offsetFacesWithHistory", () => {
            const faceList: ShapeHandle[] = Array.isArray(faces) ? [...(faces as readonly ShapeHandle[])] : [faces as ShapeHandle];
            return this.#withU32(faceList, (faceVec) =>
                this.#withF64(perItem(faceList.length, distance), (distanceVec) =>
                    this.#withI32(inputFaceHashes, (hashes) =>
                        this.#extractEvolution(this.#raw.offsetFacesWithHistory(
                            solid, faceVec, distanceVec, options.others ?? 0, tolerance, hashes, hashUpperBound,
                        )),
                    ),
                ),
            );
        });
    }

    /**
     * {@link OcctKernel.stretch} with face history. Each face of the shape is
     * reported as modified into one face of the result. When `distance` is 0,
     * the history is empty.
     */
    stretchWithHistory(
        shape: ShapeHandle,
        origin: Vec3,
        normal: Vec3,
        distance: number,
        inputFaceHashes: number[],
        hashUpperBound: number,
    ): EvolutionData {
        return wrap("stretchWithHistory", () =>
            this.#withI32(inputFaceHashes, (hashes) =>
                this.#extractEvolution(this.#raw.stretchWithHistory(
                    shape, origin.x, origin.y, origin.z, normal.x, normal.y, normal.z, distance, hashes, hashUpperBound,
                )),
            ),
        );
    }

    /**
     * {@link OcctKernel.stretchFace} with face history. Each face of the shape
     * is reported as modified into one face of the result. When `distance` is
     * 0, the history is empty.
     */
    stretchFaceWithHistory(
        shape: ShapeHandle,
        face: ShapeHandle,
        distance: number,
        inputFaceHashes: number[],
        hashUpperBound: number,
    ): EvolutionData {
        return wrap("stretchFaceWithHistory", () =>
            this.#withI32(inputFaceHashes, (hashes) =>
                this.#extractEvolution(this.#raw.stretchFaceWithHistory(shape, face, distance, hashes, hashUpperBound)),
            ),
        );
    }

    thickenWithHistory(shape: ShapeHandle, thickness: number, tolerance: number, inputFaceHashes: number[], hashUpperBound: number): EvolutionData {
        return wrap("thickenWithHistory", () => {
            return this.#withI32(inputFaceHashes, (hashes) => this.#extractEvolution(this.#raw.thickenWithHistory(shape, thickness, tolerance, hashes, hashUpperBound)));
        });
    }

    // =======================================================================
    // Extrusion Law
    // =======================================================================

    buildExtrusionLaw(profile: string, length: number, endFactor: number): ShapeHandle {
        return wrap("buildExtrusionLaw", () => handle(this.#raw.buildExtrusionLaw(profile, length, endFactor)));
    }

    trimLaw(law: ShapeHandle, first: number, last: number): ShapeHandle {
        return wrap("trimLaw", () => handle(this.#raw.trimLaw(law, first, last)));
    }

    sweepWithLaw(profile: ShapeHandle, spine: ShapeHandle, law: ShapeHandle): ShapeHandle {
        return wrap("sweepWithLaw", () => handle(this.#raw.sweepWithLaw(profile, spine, law)));
    }

    // =======================================================================
    // Healing / Repair
    // =======================================================================

    fixShape(shape: ShapeHandle): ShapeHandle {
        return wrap("fixShape", () => handle(this.#raw.fixShape(shape)));
    }

    unifySameDomain(shape: ShapeHandle): ShapeHandle {
        return wrap("unifySameDomain", () => handle(this.#raw.unifySameDomain(shape)));
    }

    /**
     * {@link OcctKernel.unifySameDomain} within the given tolerances: faces whose
     * surfaces agree within `linear` (model units) and `angular` (radians) merge,
     * as the facets of a mesh with rounded coordinates do. Zero keeps the default.
     */
    unifySameDomainWithin(shape: ShapeHandle, linear: number, angular: number): ShapeHandle {
        return wrap("unifySameDomainWithin", () => handle(this.#raw.unifySameDomainWithin(shape, linear, angular)));
    }

    isValid(shape: ShapeHandle): boolean {
        return wrap("isValid", () => this.#raw.isValid(shape));
    }

    healSolid(shape: ShapeHandle, tolerance = 1e-6): ShapeHandle {
        return wrap("healSolid", () => handle(this.#raw.healSolid(shape, tolerance)));
    }

    healFace(shape: ShapeHandle, tolerance = 1e-6): ShapeHandle {
        return wrap("healFace", () => handle(this.#raw.healFace(shape, tolerance)));
    }

    healWire(shape: ShapeHandle, tolerance = 1e-6): ShapeHandle {
        return wrap("healWire", () => handle(this.#raw.healWire(shape, tolerance)));
    }

    fixFaceOrientations(shape: ShapeHandle): ShapeHandle {
        return wrap("fixFaceOrientations", () => handle(this.#raw.fixFaceOrientations(shape)));
    }

    removeDegenerateEdges(shape: ShapeHandle): ShapeHandle {
        return wrap("removeDegenerateEdges", () => handle(this.#raw.removeDegenerateEdges(shape)));
    }

    buildCurves3d(wire: ShapeHandle): void {
        wrap("buildCurves3d", () => this.#raw.buildCurves3d(wire));
    }

    fixWireOnFace(wire: ShapeHandle, face: ShapeHandle, tolerance = 1e-6): ShapeHandle {
        return wrap("fixWireOnFace", () => handle(this.#raw.fixWireOnFace(wire, face, tolerance)));
    }

    // =======================================================================
    // XCAF Document Factories
    // =======================================================================

    /** Create a new empty XCAF document. */
    createXCAFDocument(): XCAFDocumentImpl {
        return XCAFDocumentImpl.create(this.#raw);
    }

    /**
     * Import a STEP file into a new XCAF document.
     * Preserves colors, names, and assembly structure from the STEP file.
     */
    importXCAFFromSTEP(stepData: string): XCAFDocumentImpl {
        return XCAFDocumentImpl.fromSTEP(this.#raw, stepData);
    }

    // =======================================================================
    // Memory
    // =======================================================================

    release(shape: ShapeHandle): void {
        this.#raw.release(shape);
    }

    releaseAll(): void {
        this.#raw.releaseAll();
    }

    /**
     * Mark the current arena high-water point. Every handle produced after this
     * call can be reclaimed in one step with {@link releaseSince}. Pair the two
     * around a logical operation to bulk-free intermediates instead of tracking
     * each id for individual {@link release}.
     */
    checkpoint(): number {
        return this.#raw.checkpoint();
    }

    /**
     * Release every handle allocated at or after `mark` (a value from a prior
     * {@link checkpoint}). Handles the caller wants to keep must be produced
     * before the checkpoint, or copied out; ids created after the mark become
     * invalid once this returns.
     */
    releaseSince(mark: number): void {
        this.#raw.releaseSince(mark);
    }

    get shapeCount(): number {
        return this.#raw.getShapeCount();
    }

    // =======================================================================
    // Debugging
    // =======================================================================

    /** Return a human-readable summary of a shape for debugging. */
    describe(shape: ShapeHandle): string {
        const type = this.getShapeType(shape);
        const bbox = this.getBoundingBox(shape, { useTriangulation: true });
        const dims = `[${(bbox.xmax - bbox.xmin).toFixed(2)} x ${(bbox.ymax - bbox.ymin).toFixed(2)} x ${(bbox.zmax - bbox.zmin).toFixed(2)}]`;
        const parts: string[] = [`${type} ${dims}`];

        if (type === "solid" || type === "compound" || type === "compsolid") {
            parts.push(`vol=${this.getVolume(shape).toFixed(3)}`);
            parts.push(`area=${this.getSurfaceArea(shape).toFixed(3)}`);
        }

        const faces = this.getSubShapes(shape, "face");
        const edges = this.getSubShapes(shape, "edge");
        const verts = this.getSubShapes(shape, "vertex");
        parts.push(`F:${faces.length} E:${edges.length} V:${verts.length}`);

        return parts.join(" | ");
    }

    [Symbol.dispose](): void {
        kernelRegistry.unregister(this);
        try {
            this.#raw.releaseAll();
            this.#raw.delete();
        } catch {
            // Raw kernel was already deleted externally (e.g. by an adapter
            // following Embind teardown conventions) — ignore, matching the
            // FinalizationRegistry callback's behavior.
        }
    }

    // =======================================================================
    // Raw module / kernel access (for third-party adapters)
    // =======================================================================

    /**
     * Return the underlying Emscripten module. Intended for integrators who
     * need to hand the raw module to a third-party adapter (e.g.
     * `brepjs.OcctWasmAdapter`) without bypassing {@link OcctKernel.init}.
     *
     * The module is owned by this `OcctKernel` instance — disposing the
     * kernel does not invalidate the module reference, but the raw kernel
     * obtained via {@link getRawKernel} *will* be deleted.
     */
    getRawModule(): OcctWasmModule {
        return this.#module;
    }

    /**
     * Return the underlying raw Embind kernel. Intended for integrators who
     * need to hand the raw kernel to a third-party adapter (e.g.
     * `brepjs.OcctWasmAdapter`).
     *
     * Lifecycle: the raw kernel is owned by this `OcctKernel`. Calling
     * `kernel[Symbol.dispose]()` (or letting the FinalizationRegistry collect
     * the wrapper) will `releaseAll()` and `delete()` the raw kernel — so the
     * adapter must not outlive the `OcctKernel` it was constructed from.
     * Do not call `delete()` or `releaseAll()` on the raw kernel directly.
     */
    getRawKernel(): OcctRawKernel {
        return this.#raw;
    }

    // =======================================================================
    // Private helpers
    // =======================================================================

    // Per-element push_back()/get() each cross the JS->WASM boundary. Below this
    // element count the per-element loop still beats the bulk HEAP-copy path (a
    // malloc round-trip on the way in, a typed-array view + copy on the way out);
    // above it, the single bulk copy wins (measured ~50% of cost on point methods).
    static readonly #BULK_THRESHOLD = 64;

    #makeVector<T extends { push_back(v: number): void }>(
        ctor: new () => T,
        values: number[] | ShapeHandle[] | Float64Array,
    ): T {
        const vec = new ctor();
        for (const v of values) {
            vec.push_back(v);
        }
        return vec;
    }

    // Copy an array into WASM memory in one shot, then build the vector C++-side.
    // allocBytes() may grow the heap, so the backing buffer is read after it; a
    // fresh typed-array view is layered over it at the malloc'd (aligned) offset.
    #bulkF64(values: ArrayLike<number>): EmbindVectorF64 {
        const ptr = this.#raw.allocBytes(values.length * 8);
        new Float64Array(this.#module.HEAPU32.buffer, ptr, values.length).set(values);
        try {
            return this.#raw.vectorF64FromHeap(ptr, values.length);
        } finally {
            this.#raw.freeBytes(ptr);
        }
    }

    #bulkU32(values: ArrayLike<number>): EmbindVectorU32 {
        const ptr = this.#raw.allocBytes(values.length * 4);
        new Uint32Array(this.#module.HEAPU32.buffer, ptr, values.length).set(values);
        try {
            return this.#raw.vectorU32FromHeap(ptr, values.length);
        } finally {
            this.#raw.freeBytes(ptr);
        }
    }

    #bulkI32(values: ArrayLike<number>): EmbindVectorI32 {
        const ptr = this.#raw.allocBytes(values.length * 4);
        new Int32Array(this.#module.HEAPU32.buffer, ptr, values.length).set(values);
        try {
            return this.#raw.vectorI32FromHeap(ptr, values.length);
        } finally {
            this.#raw.freeBytes(ptr);
        }
    }

    // Reverse of the #bulk* helpers: read a returned vector into a JS array.
    // Each get() is a JS->WASM crossing, so above the threshold we fetch the
    // vector's contiguous storage pointer once and copy the whole block in one
    // shot (2 crossings total, regardless of length). heap.slice() detaches a
    // copy of those WASM bytes before the typed-array view is built, so the
    // caller can free the vector afterward with no aliasing concern.
    #readVector(
        vec: EmbindVectorF64 | EmbindVectorI32 | EmbindVectorU32,
        HeapArray: Float64ArrayConstructor | Int32ArrayConstructor | Uint32ArrayConstructor,
        count: number,
    ): number[] {
        if (count < OcctKernel.#BULK_THRESHOLD) {
            const out = new Array<number>(count);
            for (let i = 0; i < count; i++) {
                out[i] = vec.get(i);
            }
            return out;
        }
        const ptr = vec.dataPtr();
        const heap = this.#module.HEAPU32.buffer as ArrayBuffer;
        const buffer = heap.slice(ptr, ptr + count * HeapArray.BYTES_PER_ELEMENT);
        return Array.from(new HeapArray(buffer));
    }

    // Read a vector to numbers, then delete it. Every call site reads-then-frees.
    #drainVector(
        vec: EmbindVectorF64 | EmbindVectorI32,
        HeapArray: Float64ArrayConstructor | Int32ArrayConstructor,
    ): number[] {
        try {
            return this.#readVector(vec, HeapArray, vec.size());
        } finally {
            vec.delete();
        }
    }

    #vecToHandles(vec: EmbindVectorU32): ShapeHandle[] {
        try {
            return this.#readVector(vec, Uint32Array, vec.size()).map((id) => handle(id));
        } finally {
            vec.delete();
        }
    }

    #makeVectorU32(ids: ShapeHandle[] | number[]): EmbindVectorU32 {
        if (ids.length < OcctKernel.#BULK_THRESHOLD) {
            return this.#makeVector(this.#module.VectorUint32, ids);
        }
        return this.#bulkU32(ids as number[]);
    }

    #makeVectorF64(values: number[] | Float64Array): EmbindVectorF64 {
        if (values.length < OcctKernel.#BULK_THRESHOLD) {
            return this.#makeVector(this.#module.VectorDouble, values);
        }
        return this.#bulkF64(values);
    }

    #makeVectorI32(values: number[]): EmbindVectorI32 {
        if (values.length < OcctKernel.#BULK_THRESHOLD) {
            return this.#makeVector(this.#module.VectorInt, values);
        }
        return this.#bulkI32(values);
    }

    // Scope guards: build a vector, run `fn` with it, and always delete it.
    // Replaces the make/try/finally/delete boilerplate at every vector-arg call
    // site so the cleanup can't be forgotten or mis-copied.
    #withU32<R>(ids: ShapeHandle[] | number[], fn: (vec: EmbindVectorU32) => R): R {
        const vec = this.#makeVectorU32(ids);
        try {
            return fn(vec);
        } finally {
            vec.delete();
        }
    }

    #withF64<R>(values: number[] | Float64Array, fn: (vec: EmbindVectorF64) => R): R {
        const vec = this.#makeVectorF64(values);
        try {
            return fn(vec);
        } finally {
            vec.delete();
        }
    }

    #withI32<R>(values: number[], fn: (vec: EmbindVectorI32) => R): R {
        const vec = this.#makeVectorI32(values);
        try {
            return fn(vec);
        } finally {
            vec.delete();
        }
    }

    #flattenPoints(points: Vec3[]): EmbindVectorF64 {
        if (points.length * 3 < OcctKernel.#BULK_THRESHOLD) {
            const vec = new this.#module.VectorDouble();
            for (const p of points) {
                vec.push_back(p.x);
                vec.push_back(p.y);
                vec.push_back(p.z);
            }
            return vec;
        }
        const flat = new Float64Array(points.length * 3);
        let j = 0;
        for (const p of points) {
            flat[j++] = p.x;
            flat[j++] = p.y;
            flat[j++] = p.z;
        }
        return this.#bulkF64(flat);
    }

    #vec2FromEmbind(vec: EmbindVectorF64): { u: number; v: number } {
        const u = vec.get(0);
        const v = vec.get(1);
        vec.delete();
        return { u, v };
    }

    #uvBoundsFromEmbind(vec: EmbindVectorF64): UVBounds {
        const result: UVBounds = {
            uMin: vec.get(0),
            uMax: vec.get(1),
            vMin: vec.get(2),
            vMax: vec.get(3),
        };
        vec.delete();
        return result;
    }

    #curvatureDataFromEmbind(vec: EmbindVectorF64): CurvatureData {
        const result: CurvatureData = {
            mean: vec.get(0),
            gaussian: vec.get(1),
            max: vec.get(2),
            min: vec.get(3),
        };
        vec.delete();
        return result;
    }

    #vec3FromEmbind(vec: EmbindVectorF64): Vec3 {
        const x = vec.get(0);
        const y = vec.get(1);
        const z = vec.get(2);
        vec.delete();
        return { x, y, z };
    }

    #extractMesh(raw: RawMeshData): Mesh {
        try {
            return this.#extractMeshFromRaw(raw);
        } finally {
            raw.delete();
        }
    }

    #extractMeshFromRaw(raw: RawMeshData): Mesh {
        const vertexCount = raw.positionCount / 3;
        const triangleCount = raw.indexCount / 3;
        const positions = new Float32Array(
            this.#module.HEAPF32.buffer.slice(
                raw.getPositionsPtr(),
                raw.getPositionsPtr() + raw.positionCount * 4,
            ),
        );
        const normals = new Float32Array(
            this.#module.HEAPF32.buffer.slice(
                raw.getNormalsPtr(),
                raw.getNormalsPtr() + raw.normalCount * 4,
            ),
        );
        const indices = new Uint32Array(
            this.#module.HEAPU32.buffer.slice(
                raw.getIndicesPtr(),
                raw.getIndicesPtr() + raw.indexCount * 4,
            ),
        );
        return { positions, normals, indices, vertexCount, triangleCount };
    }

    #extractMeshWithFaceGroups(raw: RawMeshData): Mesh {
        try {
            const mesh = this.#extractMeshFromRaw(raw);
            if (raw.faceGroupCount > 0) {
                mesh.faceGroups = new Int32Array(
                    this.#module.HEAP32.buffer.slice(
                        raw.getFaceGroupsPtr(),
                        raw.getFaceGroupsPtr() + raw.faceGroupCount * 4,
                    ),
                );
                mesh.faceGroupsIndexed = new Int32Array(
                    this.#module.HEAP32.buffer.slice(
                        raw.getFaceGroupsIndexedPtr(),
                        raw.getFaceGroupsIndexedPtr() + raw.faceGroupsIndexedCount * 4,
                    ),
                );
                mesh.faceCount = raw.faceGroupCount / 3;
            }
            return mesh;
        } finally {
            raw.delete();
        }
    }

    #decodeCurveData(raw: RawCurveData): CurveData {
        try {
            const range = { first: raw.first, last: raw.last };
            const p = this.#drainVector(raw.params, Float64Array);
            const vec3 = (i: number): Vec3 => ({ x: p[i]!, y: p[i + 1]!, z: p[i + 2]! });
            const bspline = raw.hasBSpline ? this.#extractNurbsCurve(raw.bspline) : undefined;
            switch (raw.kind) {
                case "line":
                    return { kind: "line", ...range, point: vec3(0), direction: vec3(3) };
                case "circle":
                    return { kind: "circle", ...range, center: vec3(0), axis: vec3(3), xDirection: vec3(6), radius: p[9]! };
                case "ellipse":
                case "hyperbola":
                    return {
                        kind: raw.kind,
                        ...range,
                        center: vec3(0),
                        axis: vec3(3),
                        majorDirection: vec3(6),
                        majorRadius: p[9]!,
                        minorRadius: p[10]!,
                    };
                case "parabola":
                    return { kind: "parabola", ...range, vertex: vec3(0), axis: vec3(3), xDirection: vec3(6), focal: p[9]! };
                case "bspline":
                    return { kind: "bspline", ...range, bspline: bspline! };
                default:
                    return {
                        kind: raw.kind as "bezier" | "offset" | "other",
                        ...range,
                        ...(bspline === undefined ? {} : { bspline }),
                    };
            }
        } finally {
            raw.delete();
        }
    }

    #extractNurbsCurve(raw: RawNurbsCurveData): NurbsCurveData {
        try {
            return {
                degree: raw.degree,
                rational: raw.rational,
                periodic: raw.periodic,
                knots: this.#drainVector(raw.knots, Float64Array),
                multiplicities: this.#drainVector(raw.multiplicities, Int32Array),
                poles: this.#drainVector(raw.poles, Float64Array),
                weights: this.#drainVector(raw.weights, Float64Array),
            };
        } finally {
            raw.delete();
        }
    }

    #extractNurbsSurface(raw: RawNurbsSurfaceData): NurbsSurfaceData {
        try {
            const nbV = raw.nbPolesV;
            const flat = this.#drainVector(raw.poles, Float64Array);
            const flatWeights = this.#drainVector(raw.weights, Float64Array);
            const rows = Array.from({ length: raw.nbPolesU }, (_, i) => i * nbV);
            return {
                degreeU: raw.degreeU,
                degreeV: raw.degreeV,
                poles: rows.map((start) =>
                    Array.from({ length: nbV }, (_, j) => {
                        const k = 3 * (start + j);
                        return { x: flat[k]!, y: flat[k + 1]!, z: flat[k + 2]! };
                    }),
                ),
                ...(flatWeights.length === 0
                    ? {}
                    : { weights: rows.map((start) => flatWeights.slice(start, start + nbV)) }),
                knotsU: this.#drainVector(raw.knotsU, Float64Array),
                knotsV: this.#drainVector(raw.knotsV, Float64Array),
                multiplicitiesU: this.#drainVector(raw.multiplicitiesU, Int32Array),
                multiplicitiesV: this.#drainVector(raw.multiplicitiesV, Int32Array),
                periodicU: raw.periodicU,
                periodicV: raw.periodicV,
            };
        } finally {
            raw.delete();
        }
    }

    #extractEvolution(raw: RawEvolutionData): EvolutionData {
        const modified = this.#drainVector(raw.modified, Int32Array);
        const generated = this.#drainVector(raw.generated, Int32Array);
        const deleted = this.#drainVector(raw.deleted, Int32Array);
        const edgeModified = this.#drainVector(raw.edgeModified, Int32Array);
        const edgeGenerated = this.#drainVector(raw.edgeGenerated, Int32Array);
        const edgeDeleted = this.#drainVector(raw.edgeDeleted, Int32Array);
        const firstShape = this.#drainVector(raw.firstShape, Int32Array);
        const lastShape = this.#drainVector(raw.lastShape, Int32Array);
        const spineGenerated = this.#drainVector(raw.spineGenerated, Int32Array);
        const inputShapes = this.#drainVector(raw.inputShapes, Int32Array);
        const resultCounts = this.#drainVector(raw.resultCounts, Int32Array);
        const modifiedIndexed = this.#drainVector(raw.modifiedIndexed, Int32Array);
        const generatedIndexed = this.#drainVector(raw.generatedIndexed, Int32Array);
        const deletedIndexed = this.#drainVector(raw.deletedIndexed, Int32Array);
        const edgeModifiedIndexed = this.#drainVector(raw.edgeModifiedIndexed, Int32Array);
        const edgeGeneratedIndexed = this.#drainVector(raw.edgeGeneratedIndexed, Int32Array);
        const edgeDeletedIndexed = this.#drainVector(raw.edgeDeletedIndexed, Int32Array);
        const firstShapeIndexed = this.#drainVector(raw.firstShapeIndexed, Int32Array);
        const lastShapeIndexed = this.#drainVector(raw.lastShapeIndexed, Int32Array);
        const spineGeneratedIndexed = this.#drainVector(raw.spineGeneratedIndexed, Int32Array);
        return {
            result: handle(raw.resultId),
            modified,
            generated,
            deleted,
            edgeModified,
            edgeGenerated,
            edgeDeleted,
            firstShape,
            lastShape,
            spineGenerated,
            inputShapes,
            resultCounts,
            modifiedIndexed,
            generatedIndexed,
            deletedIndexed,
            edgeModifiedIndexed,
            edgeGeneratedIndexed,
            edgeDeletedIndexed,
            firstShapeIndexed,
            lastShapeIndexed,
            spineGeneratedIndexed,
        };
    }
}
