//! IR types for the facade code generator.
//!
//! Every type uses `&'static str` and `&'static [...]` so that method
//! specifications can be expressed as compile-time constants with zero
//! allocation overhead.

/// How a facade method wraps an OCCT class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MethodKind {
    /// Instantiate OCCT class with `ctor_args`, call `Build()`, check
    /// `IsDone()`, extract `Shape()`, and store via `store()`.
    SimpleShape,

    /// Boolean operation: takes two shape IDs, builds the op, checks
    /// `HasErrors()`, and stores the result.
    BooleanOp,

    /// Fillet/chamfer pattern: takes a solid ID, a vector of edge IDs,
    /// and a scalar value. Downcasts to `TopoDS::Solid`, iterates edges
    /// with `Add(value, TopoDS::Edge(...))`.
    FilletLike,

    /// Arbitrary setup code before OCCT class instantiation. Uses
    /// `setup_code` for pre-constructor statements, then constructs with
    /// `ctor_args` and stores the result. No `Build()`/`IsDone()` check.
    SetupShape,

    /// Inline C++ body. The `setup_code` field contains the full method body
    /// (everything between the opening `try {` and closing `} catch`).
    CustomBody,

    /// Inline C++ body emitted verbatim, with no `Standard_Failure` try/catch
    /// wrapper. For methods that never call into OCCT (e.g. the marshal helpers
    /// that only touch malloc/free and raw memory), where a `Standard_Failure`
    /// catch would be dead code.
    CustomBodyRaw,

    /// Not auto-generated — the hand-written implementation uses complex
    /// multi-step logic that doesn't fit a template.
    Skip,
}

/// wasmtime implements `WasmParams` for tuples up to this many elements, so a
/// wider facade method cannot be reached through `Instance::get_typed_func`.
pub const WASMTIME_MAX_PARAMS: usize = 16;

/// A single facade method parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FacadeParam {
    /// `uint32_t` shape ID resolved via `get(id)`.
    ShapeId(&'static str),

    /// `uint32_t` XCAF document ID (a `DocumentHandle` in the crate).
    DocId(&'static str),

    /// `double` scalar value.
    Double(&'static str),

    /// `std::vector<uint32_t>` of shape IDs.
    VectorShapeIds(&'static str),

    /// `bool` flag.
    Bool(&'static str),

    /// `int` integer.
    Int(&'static str),

    /// `uint32_t` non-shape-ID integer (e.g. an arena high-water mark).
    Uint32(&'static str),

    /// `std::string` value.
    String(&'static str),

    /// `std::string` of raw bytes: a `&[u8]` in the crate, a `Uint8Array`
    /// (or any byte source Embind accepts for `std::string`) in JS.
    Bytes(&'static str),

    /// `std::vector<double>` of double values.
    VectorDouble(&'static str),

    /// `std::vector<int>` of integer values.
    VectorInt(&'static str),
}

impl FacadeParam {
    /// How many scalars this parameter becomes in the WASI C ABI.
    ///
    /// String and vector kinds cross the boundary as a pointer/length pair, so
    /// they cost two of wasmtime's tuple slots rather than one.
    pub const fn wasm_arity(self) -> usize {
        match self {
            Self::String(_)
            | Self::Bytes(_)
            | Self::VectorShapeIds(_)
            | Self::VectorDouble(_)
            | Self::VectorInt(_) => 2,
            Self::ShapeId(_)
            | Self::DocId(_)
            | Self::Double(_)
            | Self::Bool(_)
            | Self::Int(_)
            | Self::Uint32(_) => 1,
        }
    }

    /// Returns the parameter name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::ShapeId(n)
            | Self::DocId(n)
            | Self::Double(n)
            | Self::VectorShapeIds(n)
            | Self::Bool(n)
            | Self::Int(n)
            | Self::Uint32(n)
            | Self::String(n)
            | Self::Bytes(n)
            | Self::VectorDouble(n)
            | Self::VectorInt(n) => n,
        }
    }
}

/// What the method returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReturnType {
    /// A `uint32_t` shape ID stored in the arena.
    ShapeId,
    /// `bool` return.
    Bool,
    /// `void` return.
    Void,
    /// `std::vector<uint32_t>` return of plain integers.
    VectorUint32,
    /// `std::vector<uint32_t>` return of arena shape IDs. Identical to
    /// `VectorUint32` across the boundary; the crate maps it to `ShapeHandle`
    /// so an enumerated sub-shape can be passed straight back in.
    VectorShapeIds,
    /// `std::vector<double>` return.
    VectorDouble,
    /// `double` return.
    Double,
    /// `std::string` return.
    String,
    /// `std::string` of raw bytes: Embind would re-encode a `String` return as
    /// UTF-8, so this crosses as a `Uint8Array` copy (and `Vec<u8>` in the crate).
    Bytes,
    /// `int` return.
    Int,
    /// `std::vector<int>` return.
    VectorInt,
    /// `std::vector<int>` packed as `[n, n + 1 offsets, values]`. Identical to
    /// `VectorInt` across the boundary; the crate maps it to `IndexedAncestors`.
    Ancestors,
    /// `BBoxData` return (bounding box struct).
    BBoxData,
    /// `NurbsCurveData` return (NURBS curve data struct).
    NurbsCurveData,
    /// `CurveData` return (exact parameters of an edge's curve).
    CurveData,
    /// `SurfaceData` return (exact parameters of a face's surface).
    SurfaceData,
    /// `EvolutionData` return (face evolution tracking struct).
    EvolutionData,
    /// `MeshData` return (tessellation mesh struct).
    MeshData,
    /// `MeshBatchData` return (batched tessellation mesh struct).
    MeshBatchData,
    /// `EdgeData` return (wireframe edge data struct).
    EdgeData,
    /// `ProjectionData` return (HLR projection data struct).
    ProjectionData,
    /// `uint32_t` return (non-shape-ID integer, e.g. a count).
    Uint32,
    /// `uint32_t` XCAF document ID (a `DocumentHandle` in the crate).
    DocId,
    /// `XCAFLabelInfo` return (XCAF label info struct).
    XCAFLabelInfo,
}

/// A complete facade method specification.
///
/// Each spec declaratively describes one method of `OcctKernel` so the
/// code generator can emit both the C++ implementation and the Embind
/// binding from a single source of truth.
#[derive(Debug, Clone, Copy)]
pub struct MethodSpec {
    /// Facade method name (e.g. `"makeBox"`).
    pub name: &'static str,

    /// Generation strategy.
    pub kind: MethodKind,

    /// Ordered parameter list.
    pub params: &'static [FacadeParam],

    /// OCCT class to instantiate (e.g. `"BRepPrimAPI_MakeBox"`).
    pub occt_class: &'static str,

    /// C++ expression passed to the OCCT constructor.
    pub ctor_args: &'static str,

    /// C++ statements emitted before the OCCT constructor (e.g. `gp_Trsf` setup).
    /// Used by `SetupShape`. Empty string for other kinds.
    pub setup_code: &'static str,

    /// `#include` directives required beyond the OCCT class header.
    pub includes: &'static [&'static str],

    /// Logical grouping for the generated source file (e.g. `"primitives"`).
    pub category: &'static str,

    /// Return type of the method.
    pub return_type: ReturnType,
}

impl MethodSpec {
    /// Methods excluded from the WASI C-ABI and the Rust crate. The "marshal"
    /// helpers (`allocBytes`, `freeBytes`, `vector*FromHeap`) only speed up the
    /// Embind/JS boundary; the crate marshals through wasmtime linear memory
    /// directly. The "vfs" methods hand data over through Emscripten's virtual
    /// filesystem, which the standalone WASI build does not have. The "testing"
    /// methods let the npm package's suite see inside the facade, and are not API.
    pub fn embind_only(&self) -> bool {
        matches!(self.category, "marshal" | "vfs" | "testing")
    }

    /// Whether this method can be reached from the wasmtime host binding.
    ///
    /// `Skip` methods are hand-written, and anything wider than
    /// [`WASMTIME_MAX_PARAMS`] has no `WasmParams` impl to bind against. Such
    /// methods still ship in the Embind (npm) build; they are simply absent
    /// from the Rust crate.
    ///
    /// The ceiling applies to the FLATTENED signature: a vector or string
    /// parameter crosses as a pointer/length pair, so counting facade
    /// parameters would let a method through that the host cannot bind.
    pub fn has_wasi_binding(&self) -> bool {
        !matches!(self.kind, MethodKind::Skip)
            && self.flattened_param_count() <= WASMTIME_MAX_PARAMS
    }

    /// Width of this method's WASI signature in wasm scalars.
    pub fn flattened_param_count(&self) -> usize {
        self.params.iter().map(|p| p.wasm_arity()).sum()
    }
}
