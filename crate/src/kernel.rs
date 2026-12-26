//! WASM host implementation for the OCCT kernel.
//!
//! Manages the wasmtime `Engine`, `Store`, and `Instance`, and provides
//! helper methods for memory transfer across the WASM boundary.

use wasmtime::{
    Engine, Instance, Linker, Memory, Module, ResourceLimiter, Store, StoreLimits, TypedFunc,
};

use crate::error::{OcctError, OcctResult};
use crate::host::HostState;
use crate::kernel_generated::GeneratedFuncs;
use crate::types::{
    BoundingBox, CurveData, CurveGeometry, EdgeData, EvolutionData, IndexedAncestors, LabelInfo,
    Mesh, MeshBatch, NurbsCurveData, NurbsSurfaceData, ProjectionData, ShapeHandle, SurfaceData,
    SurfaceFrame, Vec3,
};

/// Brotli-compressed WASM binary, embedded at compile time.
///
/// The uncompressed binary is ~21 MB; brotli brings it to ~4 MB.
/// [`OcctKernel::compile()`] decompresses it.
static WASM_BINARY: &[u8] = include_bytes!("occt-wasm.wasm.br");

/// wasmtime adds the deadline to the current epoch without an overflow check,
/// so `u64::MAX` itself would wrap to a deadline in the past.
const NO_DEADLINE: u64 = u64::MAX / 2;

/// The OCCT CAD kernel, backed by a sandboxed WASM module.
///
/// Create an instance with [`OcctKernel::new()`], then call methods to
/// create and manipulate shapes. All shapes live in an arena inside the
/// WASM module and are referenced by [`ShapeHandle`].
///
/// # Example
///
/// ```no_run
/// use occt_wasm::{OcctKernel, ShapeHandle};
///
/// let mut kernel = OcctKernel::new().unwrap();
/// let box_shape = kernel.make_box(10.0, 20.0, 30.0).unwrap();
/// let volume = kernel.get_volume(box_shape).unwrap();
/// assert!((volume - 6000.0).abs() < 1.0);
/// ```
pub struct OcctKernel {
    pub(crate) store: Store<HostState>,
    pub(crate) instance: Instance,
    pub(crate) memory: Memory,

    // Lifecycle + error functions
    pub(crate) fn_has_error: TypedFunc<(), i32>,
    pub(crate) fn_get_error: TypedFunc<(), i32>,
    pub(crate) fn_get_error_len: TypedFunc<(), u32>,

    // Memory management
    pub(crate) fn_alloc: TypedFunc<u32, u32>,
    pub(crate) fn_free: TypedFunc<u32, ()>,

    // Result buffer accessors
    pub(crate) fn_get_string_result: TypedFunc<(), i32>,
    pub(crate) fn_get_string_result_len: TypedFunc<(), u32>,
    pub(crate) fn_get_vec_u32_result: TypedFunc<(), i32>,
    pub(crate) fn_get_vec_u32_result_len: TypedFunc<(), u32>,
    pub(crate) fn_get_vec_f64_result: TypedFunc<(), i32>,
    pub(crate) fn_get_vec_f64_result_len: TypedFunc<(), u32>,
    pub(crate) fn_get_vec_i32_result: TypedFunc<(), i32>,
    pub(crate) fn_get_vec_i32_result_len: TypedFunc<(), u32>,

    // BBox accessors
    pub(crate) fn_get_bbox_xmin: TypedFunc<(), f64>,
    pub(crate) fn_get_bbox_ymin: TypedFunc<(), f64>,
    pub(crate) fn_get_bbox_zmin: TypedFunc<(), f64>,
    pub(crate) fn_get_bbox_xmax: TypedFunc<(), f64>,
    pub(crate) fn_get_bbox_ymax: TypedFunc<(), f64>,
    pub(crate) fn_get_bbox_zmax: TypedFunc<(), f64>,

    // Mesh accessors
    pub(crate) fn_get_mesh_positions: TypedFunc<(), i32>,
    pub(crate) fn_get_mesh_positions_len: TypedFunc<(), i32>,
    pub(crate) fn_get_mesh_normals: TypedFunc<(), i32>,
    pub(crate) fn_get_mesh_normals_len: TypedFunc<(), i32>,
    pub(crate) fn_get_mesh_indices: TypedFunc<(), i32>,
    pub(crate) fn_get_mesh_indices_len: TypedFunc<(), i32>,
    pub(crate) fn_get_mesh_face_groups: TypedFunc<(), i32>,
    pub(crate) fn_get_mesh_face_groups_len: TypedFunc<(), i32>,
    pub(crate) fn_get_mesh_face_groups_indexed: TypedFunc<(), i32>,
    pub(crate) fn_get_mesh_face_groups_indexed_len: TypedFunc<(), i32>,

    // MeshBatch accessors
    pub(crate) fn_get_mesh_batch_positions: TypedFunc<(), i32>,
    pub(crate) fn_get_mesh_batch_positions_len: TypedFunc<(), i32>,
    pub(crate) fn_get_mesh_batch_normals: TypedFunc<(), i32>,
    pub(crate) fn_get_mesh_batch_normals_len: TypedFunc<(), i32>,
    pub(crate) fn_get_mesh_batch_indices: TypedFunc<(), i32>,
    pub(crate) fn_get_mesh_batch_indices_len: TypedFunc<(), i32>,
    pub(crate) fn_get_mesh_batch_shape_offsets: TypedFunc<(), i32>,
    pub(crate) fn_get_mesh_batch_shape_count: TypedFunc<(), i32>,

    // Edge accessors
    pub(crate) fn_get_edge_points: TypedFunc<(), i32>,
    pub(crate) fn_get_edge_points_len: TypedFunc<(), i32>,
    pub(crate) fn_get_edge_groups: TypedFunc<(), i32>,
    pub(crate) fn_get_edge_groups_len: TypedFunc<(), i32>,
    pub(crate) fn_get_edge_groups_indexed: TypedFunc<(), i32>,
    pub(crate) fn_get_edge_groups_indexed_len: TypedFunc<(), i32>,

    // NURBS accessors
    pub(crate) fn_get_nurbs_degree: TypedFunc<(), i32>,
    pub(crate) fn_get_nurbs_rational: TypedFunc<(), i32>,
    pub(crate) fn_get_nurbs_periodic: TypedFunc<(), i32>,
    pub(crate) fn_get_nurbs_knots: TypedFunc<(), i32>,
    pub(crate) fn_get_nurbs_knots_len: TypedFunc<(), u32>,
    pub(crate) fn_get_nurbs_multiplicities: TypedFunc<(), i32>,
    pub(crate) fn_get_nurbs_multiplicities_len: TypedFunc<(), u32>,
    pub(crate) fn_get_nurbs_poles: TypedFunc<(), i32>,
    pub(crate) fn_get_nurbs_poles_len: TypedFunc<(), u32>,
    pub(crate) fn_get_nurbs_weights: TypedFunc<(), i32>,
    pub(crate) fn_get_nurbs_weights_len: TypedFunc<(), u32>,

    // Curve geometry accessors
    pub(crate) fn_get_curve_kind: TypedFunc<(), i32>,
    pub(crate) fn_get_curve_kind_len: TypedFunc<(), u32>,
    pub(crate) fn_get_curve_first: TypedFunc<(), f64>,
    pub(crate) fn_get_curve_last: TypedFunc<(), f64>,
    pub(crate) fn_get_curve_params: TypedFunc<(), i32>,
    pub(crate) fn_get_curve_params_len: TypedFunc<(), u32>,
    pub(crate) fn_get_curve_has_bspline: TypedFunc<(), i32>,

    // Surface geometry accessors
    pub(crate) fn_get_surface_kind: TypedFunc<(), i32>,
    pub(crate) fn_get_surface_kind_len: TypedFunc<(), u32>,
    pub(crate) fn_get_surface_is_direct: TypedFunc<(), i32>,
    pub(crate) fn_get_surface_params: TypedFunc<(), i32>,
    pub(crate) fn_get_surface_params_len: TypedFunc<(), u32>,
    pub(crate) fn_get_surface_has_bspline: TypedFunc<(), i32>,
    pub(crate) fn_get_surface_degree_u: TypedFunc<(), i32>,
    pub(crate) fn_get_surface_degree_v: TypedFunc<(), i32>,
    pub(crate) fn_get_surface_nb_poles_u: TypedFunc<(), i32>,
    pub(crate) fn_get_surface_nb_poles_v: TypedFunc<(), i32>,
    pub(crate) fn_get_surface_periodic_u: TypedFunc<(), i32>,
    pub(crate) fn_get_surface_periodic_v: TypedFunc<(), i32>,
    pub(crate) fn_get_surface_knots_u: TypedFunc<(), i32>,
    pub(crate) fn_get_surface_knots_u_len: TypedFunc<(), u32>,
    pub(crate) fn_get_surface_knots_v: TypedFunc<(), i32>,
    pub(crate) fn_get_surface_knots_v_len: TypedFunc<(), u32>,
    pub(crate) fn_get_surface_multiplicities_u: TypedFunc<(), i32>,
    pub(crate) fn_get_surface_multiplicities_u_len: TypedFunc<(), u32>,
    pub(crate) fn_get_surface_multiplicities_v: TypedFunc<(), i32>,
    pub(crate) fn_get_surface_multiplicities_v_len: TypedFunc<(), u32>,
    pub(crate) fn_get_surface_poles: TypedFunc<(), i32>,
    pub(crate) fn_get_surface_poles_len: TypedFunc<(), u32>,
    pub(crate) fn_get_surface_weights: TypedFunc<(), i32>,
    pub(crate) fn_get_surface_weights_len: TypedFunc<(), u32>,

    // Evolution accessors
    pub(crate) fn_get_evo_result_id: TypedFunc<(), u32>,
    pub(crate) fn_get_evo_modified: TypedFunc<(), i32>,
    pub(crate) fn_get_evo_modified_len: TypedFunc<(), u32>,
    pub(crate) fn_get_evo_generated: TypedFunc<(), i32>,
    pub(crate) fn_get_evo_generated_len: TypedFunc<(), u32>,
    pub(crate) fn_get_evo_deleted: TypedFunc<(), i32>,
    pub(crate) fn_get_evo_deleted_len: TypedFunc<(), u32>,
    pub(crate) fn_get_evo_edge_modified: TypedFunc<(), i32>,
    pub(crate) fn_get_evo_edge_modified_len: TypedFunc<(), u32>,
    pub(crate) fn_get_evo_edge_generated: TypedFunc<(), i32>,
    pub(crate) fn_get_evo_edge_generated_len: TypedFunc<(), u32>,
    pub(crate) fn_get_evo_edge_deleted: TypedFunc<(), i32>,
    pub(crate) fn_get_evo_edge_deleted_len: TypedFunc<(), u32>,
    pub(crate) fn_get_evo_first_shape: TypedFunc<(), i32>,
    pub(crate) fn_get_evo_first_shape_len: TypedFunc<(), u32>,
    pub(crate) fn_get_evo_last_shape: TypedFunc<(), i32>,
    pub(crate) fn_get_evo_last_shape_len: TypedFunc<(), u32>,
    pub(crate) fn_get_evo_spine_generated: TypedFunc<(), i32>,
    pub(crate) fn_get_evo_spine_generated_len: TypedFunc<(), u32>,

    // Projection accessors
    pub(crate) fn_get_proj_visible_outline: TypedFunc<(), u32>,
    pub(crate) fn_get_proj_visible_smooth: TypedFunc<(), u32>,
    pub(crate) fn_get_proj_visible_sharp: TypedFunc<(), u32>,
    pub(crate) fn_get_proj_hidden_outline: TypedFunc<(), u32>,
    pub(crate) fn_get_proj_hidden_smooth: TypedFunc<(), u32>,
    pub(crate) fn_get_proj_hidden_sharp: TypedFunc<(), u32>,

    // Label info accessors
    pub(crate) fn_get_label_info_label_id: TypedFunc<(), i32>,
    pub(crate) fn_get_label_info_name: TypedFunc<(), i32>,
    pub(crate) fn_get_label_info_name_len: TypedFunc<(), u32>,
    pub(crate) fn_get_label_info_has_color: TypedFunc<(), i32>,
    pub(crate) fn_get_label_info_r: TypedFunc<(), f64>,
    pub(crate) fn_get_label_info_g: TypedFunc<(), f64>,
    pub(crate) fn_get_label_info_b: TypedFunc<(), f64>,
    pub(crate) fn_get_label_info_is_assembly: TypedFunc<(), i32>,
    pub(crate) fn_get_label_info_is_component: TypedFunc<(), i32>,
    pub(crate) fn_get_label_info_shape_id: TypedFunc<(), u32>,

    // Generated method handles
    pub(crate) generated: GeneratedFuncs,
}

impl OcctKernel {
    /// Create a new OCCT kernel instance.
    ///
    /// Decompresses and compiles the embedded WASM binary, then initializes
    /// the OCCT runtime. Compiling is most of that cost; to pay it once for
    /// many kernels, or once across processes, see [`OcctKernel::compile()`].
    pub fn new() -> OcctResult<Self> {
        let engine = Engine::new(&Self::engine_config())?;
        Self::from_module(&Self::compile(&engine)?)
    }

    /// The `wasmtime` features the embedded module needs.
    ///
    /// Build the [`Engine`] passed to [`OcctKernel::compile()`] from this,
    /// adding any settings of your own. wasmtime's compilation cache sits
    /// behind its `cache` feature, which this crate leaves off; to use it,
    /// enable `cache` on your own `wasmtime` dependency of the same version.
    #[must_use]
    pub fn engine_config() -> wasmtime::Config {
        let mut config = wasmtime::Config::new();
        config.wasm_simd(true);
        config.wasm_tail_call(true);
        // The WASM binary uses wasm-opt --experimental-new-eh to convert
        // Emscripten's legacy exceptions to the new (exnref) encoding.
        config.wasm_exceptions(true);
        config
    }

    /// Stop any call that is still running `ticks` epochs from now.
    ///
    /// The engine must have
    /// [`epoch_interruption`](wasmtime::Config::epoch_interruption) on, and
    /// your program moves the epoch with [`Engine::increment_epoch`], usually
    /// from a timer thread. On other engines this has no effect. One tick
    /// counts for every kernel of the engine.
    ///
    /// The deadline stays until you set the next one, so set it before each
    /// call that you want to limit. A new kernel has no deadline, and
    /// `u64::MAX` removes one.
    ///
    /// A call that passes the deadline returns [`OcctError::Interrupted`].
    /// The deadline stops only WebAssembly code. The Rust code that copies a
    /// result, such as a large mesh, does not stop, so a call can end later
    /// than its deadline. After an interruption the kernel's state is undefined: drop it, and
    /// instantiate a new one from the same module.
    ///
    /// # Example
    ///
    /// ```no_run
    /// use std::time::Duration;
    ///
    /// use occt_wasm::{OcctError, OcctKernel};
    /// use occt_wasm::wasmtime::Engine;
    ///
    /// let mut config = OcctKernel::engine_config();
    /// config.epoch_interruption(true);
    /// let engine = Engine::new(&config)?;
    /// let ticker = engine.clone();
    /// std::thread::spawn(move || loop {
    ///     std::thread::sleep(Duration::from_millis(100));
    ///     ticker.increment_epoch();
    /// });
    ///
    /// let mut kernel = OcctKernel::from_module(&OcctKernel::compile(&engine)?)?;
    /// # let step = String::new();
    /// kernel.set_epoch_deadline(50);
    /// match kernel.import_step(&step) {
    ///     Err(OcctError::Interrupted) => eprintln!("took more than 5 seconds"),
    ///     other => { other?; }
    /// }
    /// # Ok::<(), occt_wasm::OcctError>(())
    /// ```
    pub fn set_epoch_deadline(&mut self, ticks: u64) {
        self.store.set_epoch_deadline(ticks.min(NO_DEADLINE));
    }

    /// Decompress the embedded WASM binary and compile it for `engine`.
    ///
    /// One [`Module`] creates any number of kernels through
    /// [`OcctKernel::from_module()`], each with its own memory. To skip
    /// compiling in later processes, save it with [`Module::serialize`] and
    /// load it back with [`Module::deserialize`] on an engine built from the
    /// same [`OcctKernel::engine_config()`].
    ///
    /// # Example
    ///
    /// ```no_run
    /// use occt_wasm::OcctKernel;
    /// use occt_wasm::wasmtime::Engine;
    ///
    /// let engine = Engine::new(&OcctKernel::engine_config())?;
    /// let module = OcctKernel::compile(&engine)?;
    /// let mut a = OcctKernel::from_module(&module)?;
    /// let mut b = OcctKernel::from_module(&module)?;
    /// # Ok::<(), occt_wasm::OcctError>(())
    /// ```
    pub fn compile(engine: &Engine) -> OcctResult<Module> {
        Ok(Module::new(engine, decompress_wasm()?)?)
    }

    /// Instantiate a kernel from a module made by [`OcctKernel::compile()`].
    pub fn from_module(module: &Module) -> OcctResult<Self> {
        Self::from_module_with_limiter(module, StoreLimits::default())
    }

    /// Instantiate a kernel whose memory and table growth `limiter` approves.
    ///
    /// [`StoreLimitsBuilder`](wasmtime::StoreLimitsBuilder) covers the usual
    /// case, a cap on linear memory. The module starts with 128 MiB, so a
    /// smaller cap fails here.
    ///
    /// A refused memory growth traps the call that needed it, which returns
    /// [`OcctError::MemoryLimit`]. After that error the kernel's state is
    /// undefined: drop it, and instantiate a new one from the same module.
    ///
    /// # Example
    ///
    /// ```no_run
    /// use occt_wasm::{OcctError, OcctKernel};
    /// use occt_wasm::wasmtime::{Engine, StoreLimitsBuilder};
    ///
    /// let engine = Engine::new(&OcctKernel::engine_config())?;
    /// let module = OcctKernel::compile(&engine)?;
    /// let limits = StoreLimitsBuilder::new().memory_size(512 << 20).build();
    /// let mut kernel = OcctKernel::from_module_with_limiter(&module, limits)?;
    /// # let step = String::new();
    /// match kernel.import_step(&step) {
    ///     Err(OcctError::MemoryLimit { requested, .. }) => {
    ///         eprintln!("needs more than 512 MiB (asked for {requested} bytes)");
    ///     }
    ///     other => { other?; }
    /// }
    /// # Ok::<(), occt_wasm::OcctError>(())
    /// ```
    #[allow(clippy::too_many_lines)]
    pub fn from_module_with_limiter(
        module: &Module,
        limiter: impl ResourceLimiter + Sync + 'static,
    ) -> OcctResult<Self> {
        let engine = module.engine();
        let mut store = Store::new(engine, HostState::new(Box::new(limiter)));
        store.limiter(|state| state);
        // A store starts with a deadline that already passed.
        store.set_epoch_deadline(NO_DEADLINE);
        let mut linker = Linker::new(engine);
        crate::host::define_imports(&mut linker)?;
        // An import a future build adds instantiates as a trap instead of
        // failing `new()`; it only matters if it is ever called.
        linker.define_unknown_imports_as_traps(module)?;
        let instance = linker.instantiate(&mut store, module)?;

        let memory = instance
            .get_memory(&mut store, "memory")
            .ok_or_else(|| OcctError::Memory("no memory export".to_owned()))?;

        // A WASI reactor runs its C++ static constructors in `_initialize`, which
        // the host must call before any other export. Skipping it leaves globals
        // such as `std::cout` unconstructed, and OCCT's STEP code traps without them.
        let initialize: TypedFunc<(), ()> = instance.get_typed_func(&mut store, "_initialize")?;
        initialize.call(&mut store, ())?;

        // Call occt_init
        let init: TypedFunc<(), i32> = instance.get_typed_func(&mut store, "occt_init")?;
        let result = init.call(&mut store, ())?;
        if result != 0 {
            return Err(OcctError::Memory("occt_init failed".to_owned()));
        }

        // Resolve all accessor functions
        macro_rules! get_fn {
            ($name:expr => $ret:ty) => {
                instance.get_typed_func::<(), $ret>(&mut store, $name)?
            };
            ($name:expr, $param:ty => $ret:ty) => {
                instance.get_typed_func::<$param, $ret>(&mut store, $name)?
            };
        }

        let generated = GeneratedFuncs::resolve(&instance, &mut store)?;

        Ok(Self {
            memory,
            instance,

            fn_has_error: get_fn!("occt_has_error" => i32),
            fn_get_error: get_fn!("occt_get_error" => i32),
            fn_get_error_len: get_fn!("occt_get_error_len" => u32),
            fn_alloc: get_fn!("occt_alloc", u32 => u32),
            fn_free: get_fn!("occt_free", u32 => ()),

            fn_get_string_result: get_fn!("occt_get_string_result" => i32),
            fn_get_string_result_len: get_fn!("occt_get_string_result_len" => u32),
            fn_get_vec_u32_result: get_fn!("occt_get_vec_u32_result" => i32),
            fn_get_vec_u32_result_len: get_fn!("occt_get_vec_u32_result_len" => u32),
            fn_get_vec_f64_result: get_fn!("occt_get_vec_f64_result" => i32),
            fn_get_vec_f64_result_len: get_fn!("occt_get_vec_f64_result_len" => u32),
            fn_get_vec_i32_result: get_fn!("occt_get_vec_i32_result" => i32),
            fn_get_vec_i32_result_len: get_fn!("occt_get_vec_i32_result_len" => u32),

            fn_get_bbox_xmin: get_fn!("occt_get_bbox_xmin" => f64),
            fn_get_bbox_ymin: get_fn!("occt_get_bbox_ymin" => f64),
            fn_get_bbox_zmin: get_fn!("occt_get_bbox_zmin" => f64),
            fn_get_bbox_xmax: get_fn!("occt_get_bbox_xmax" => f64),
            fn_get_bbox_ymax: get_fn!("occt_get_bbox_ymax" => f64),
            fn_get_bbox_zmax: get_fn!("occt_get_bbox_zmax" => f64),

            fn_get_mesh_positions: get_fn!("occt_get_mesh_positions" => i32),
            fn_get_mesh_positions_len: get_fn!("occt_get_mesh_positions_len" => i32),
            fn_get_mesh_normals: get_fn!("occt_get_mesh_normals" => i32),
            fn_get_mesh_normals_len: get_fn!("occt_get_mesh_normals_len" => i32),
            fn_get_mesh_indices: get_fn!("occt_get_mesh_indices" => i32),
            fn_get_mesh_indices_len: get_fn!("occt_get_mesh_indices_len" => i32),
            fn_get_mesh_face_groups: get_fn!("occt_get_mesh_face_groups" => i32),
            fn_get_mesh_face_groups_len: get_fn!("occt_get_mesh_face_groups_len" => i32),
            fn_get_mesh_face_groups_indexed: get_fn!("occt_get_mesh_face_groups_indexed" => i32),
            fn_get_mesh_face_groups_indexed_len: get_fn!("occt_get_mesh_face_groups_indexed_len" => i32),

            fn_get_mesh_batch_positions: get_fn!("occt_get_mesh_batch_positions" => i32),
            fn_get_mesh_batch_positions_len: get_fn!("occt_get_mesh_batch_positions_len" => i32),
            fn_get_mesh_batch_normals: get_fn!("occt_get_mesh_batch_normals" => i32),
            fn_get_mesh_batch_normals_len: get_fn!("occt_get_mesh_batch_normals_len" => i32),
            fn_get_mesh_batch_indices: get_fn!("occt_get_mesh_batch_indices" => i32),
            fn_get_mesh_batch_indices_len: get_fn!("occt_get_mesh_batch_indices_len" => i32),
            fn_get_mesh_batch_shape_offsets: get_fn!("occt_get_mesh_batch_shape_offsets" => i32),
            fn_get_mesh_batch_shape_count: get_fn!("occt_get_mesh_batch_shape_count" => i32),

            fn_get_edge_points: get_fn!("occt_get_edge_points" => i32),
            fn_get_edge_points_len: get_fn!("occt_get_edge_points_len" => i32),
            fn_get_edge_groups: get_fn!("occt_get_edge_groups" => i32),
            fn_get_edge_groups_len: get_fn!("occt_get_edge_groups_len" => i32),
            fn_get_edge_groups_indexed: get_fn!("occt_get_edge_groups_indexed" => i32),
            fn_get_edge_groups_indexed_len: get_fn!("occt_get_edge_groups_indexed_len" => i32),

            fn_get_nurbs_degree: get_fn!("occt_get_nurbs_degree" => i32),
            fn_get_nurbs_rational: get_fn!("occt_get_nurbs_rational" => i32),
            fn_get_nurbs_periodic: get_fn!("occt_get_nurbs_periodic" => i32),
            fn_get_nurbs_knots: get_fn!("occt_get_nurbs_knots" => i32),
            fn_get_nurbs_knots_len: get_fn!("occt_get_nurbs_knots_len" => u32),
            fn_get_nurbs_multiplicities: get_fn!("occt_get_nurbs_multiplicities" => i32),
            fn_get_nurbs_multiplicities_len: get_fn!("occt_get_nurbs_multiplicities_len" => u32),
            fn_get_nurbs_poles: get_fn!("occt_get_nurbs_poles" => i32),
            fn_get_nurbs_poles_len: get_fn!("occt_get_nurbs_poles_len" => u32),
            fn_get_nurbs_weights: get_fn!("occt_get_nurbs_weights" => i32),
            fn_get_nurbs_weights_len: get_fn!("occt_get_nurbs_weights_len" => u32),

            fn_get_curve_kind: get_fn!("occt_get_curve_kind" => i32),
            fn_get_curve_kind_len: get_fn!("occt_get_curve_kind_len" => u32),
            fn_get_curve_first: get_fn!("occt_get_curve_first" => f64),
            fn_get_curve_last: get_fn!("occt_get_curve_last" => f64),
            fn_get_curve_params: get_fn!("occt_get_curve_params" => i32),
            fn_get_curve_params_len: get_fn!("occt_get_curve_params_len" => u32),
            fn_get_curve_has_bspline: get_fn!("occt_get_curve_has_bspline" => i32),

            fn_get_surface_kind: get_fn!("occt_get_surface_kind" => i32),
            fn_get_surface_kind_len: get_fn!("occt_get_surface_kind_len" => u32),
            fn_get_surface_is_direct: get_fn!("occt_get_surface_is_direct" => i32),
            fn_get_surface_params: get_fn!("occt_get_surface_params" => i32),
            fn_get_surface_params_len: get_fn!("occt_get_surface_params_len" => u32),
            fn_get_surface_has_bspline: get_fn!("occt_get_surface_has_bspline" => i32),
            fn_get_surface_degree_u: get_fn!("occt_get_surface_degree_u" => i32),
            fn_get_surface_degree_v: get_fn!("occt_get_surface_degree_v" => i32),
            fn_get_surface_nb_poles_u: get_fn!("occt_get_surface_nb_poles_u" => i32),
            fn_get_surface_nb_poles_v: get_fn!("occt_get_surface_nb_poles_v" => i32),
            fn_get_surface_periodic_u: get_fn!("occt_get_surface_periodic_u" => i32),
            fn_get_surface_periodic_v: get_fn!("occt_get_surface_periodic_v" => i32),
            fn_get_surface_knots_u: get_fn!("occt_get_surface_knots_u" => i32),
            fn_get_surface_knots_u_len: get_fn!("occt_get_surface_knots_u_len" => u32),
            fn_get_surface_knots_v: get_fn!("occt_get_surface_knots_v" => i32),
            fn_get_surface_knots_v_len: get_fn!("occt_get_surface_knots_v_len" => u32),
            fn_get_surface_multiplicities_u: get_fn!("occt_get_surface_multiplicities_u" => i32),
            fn_get_surface_multiplicities_u_len: get_fn!("occt_get_surface_multiplicities_u_len" => u32),
            fn_get_surface_multiplicities_v: get_fn!("occt_get_surface_multiplicities_v" => i32),
            fn_get_surface_multiplicities_v_len: get_fn!("occt_get_surface_multiplicities_v_len" => u32),
            fn_get_surface_poles: get_fn!("occt_get_surface_poles" => i32),
            fn_get_surface_poles_len: get_fn!("occt_get_surface_poles_len" => u32),
            fn_get_surface_weights: get_fn!("occt_get_surface_weights" => i32),
            fn_get_surface_weights_len: get_fn!("occt_get_surface_weights_len" => u32),

            fn_get_evo_result_id: get_fn!("occt_get_evo_result_id" => u32),
            fn_get_evo_modified: get_fn!("occt_get_evo_modified" => i32),
            fn_get_evo_modified_len: get_fn!("occt_get_evo_modified_len" => u32),
            fn_get_evo_generated: get_fn!("occt_get_evo_generated" => i32),
            fn_get_evo_generated_len: get_fn!("occt_get_evo_generated_len" => u32),
            fn_get_evo_deleted: get_fn!("occt_get_evo_deleted" => i32),
            fn_get_evo_deleted_len: get_fn!("occt_get_evo_deleted_len" => u32),
            fn_get_evo_edge_modified: get_fn!("occt_get_evo_edge_modified" => i32),
            fn_get_evo_edge_modified_len: get_fn!("occt_get_evo_edge_modified_len" => u32),
            fn_get_evo_edge_generated: get_fn!("occt_get_evo_edge_generated" => i32),
            fn_get_evo_edge_generated_len: get_fn!("occt_get_evo_edge_generated_len" => u32),
            fn_get_evo_edge_deleted: get_fn!("occt_get_evo_edge_deleted" => i32),
            fn_get_evo_edge_deleted_len: get_fn!("occt_get_evo_edge_deleted_len" => u32),
            fn_get_evo_first_shape: get_fn!("occt_get_evo_first_shape" => i32),
            fn_get_evo_first_shape_len: get_fn!("occt_get_evo_first_shape_len" => u32),
            fn_get_evo_last_shape: get_fn!("occt_get_evo_last_shape" => i32),
            fn_get_evo_last_shape_len: get_fn!("occt_get_evo_last_shape_len" => u32),
            fn_get_evo_spine_generated: get_fn!("occt_get_evo_spine_generated" => i32),
            fn_get_evo_spine_generated_len: get_fn!("occt_get_evo_spine_generated_len" => u32),

            fn_get_proj_visible_outline: get_fn!("occt_get_proj_visible_outline" => u32),
            fn_get_proj_visible_smooth: get_fn!("occt_get_proj_visible_smooth" => u32),
            fn_get_proj_visible_sharp: get_fn!("occt_get_proj_visible_sharp" => u32),
            fn_get_proj_hidden_outline: get_fn!("occt_get_proj_hidden_outline" => u32),
            fn_get_proj_hidden_smooth: get_fn!("occt_get_proj_hidden_smooth" => u32),
            fn_get_proj_hidden_sharp: get_fn!("occt_get_proj_hidden_sharp" => u32),

            fn_get_label_info_label_id: get_fn!("occt_get_label_info_label_id" => i32),
            fn_get_label_info_name: get_fn!("occt_get_label_info_name" => i32),
            fn_get_label_info_name_len: get_fn!("occt_get_label_info_name_len" => u32),
            fn_get_label_info_has_color: get_fn!("occt_get_label_info_has_color" => i32),
            fn_get_label_info_r: get_fn!("occt_get_label_info_r" => f64),
            fn_get_label_info_g: get_fn!("occt_get_label_info_g" => f64),
            fn_get_label_info_b: get_fn!("occt_get_label_info_b" => f64),
            fn_get_label_info_is_assembly: get_fn!("occt_get_label_info_is_assembly" => i32),
            fn_get_label_info_is_component: get_fn!("occt_get_label_info_is_component" => i32),
            fn_get_label_info_shape_id: get_fn!("occt_get_label_info_shape_id" => u32),

            generated,
            store,
        })
    }

    // === Memory helpers ===

    /// Write bytes into WASM linear memory via `occt_alloc`.
    pub(crate) fn write_bytes(&mut self, data: &[u8]) -> OcctResult<u32> {
        let ptr = self.fn_alloc.call(&mut self.store, data.len() as u32)?;
        if ptr == 0 {
            core::hint::cold_path();
            return Err(OcctError::Memory("allocation failed".to_owned()));
        }
        let mem = self.memory.data_mut(&mut self.store);
        let start = ptr as usize;
        let end = start + data.len();
        if end > mem.len() {
            core::hint::cold_path();
            return Err(OcctError::Memory("write out of bounds".to_owned()));
        }
        mem[start..end].copy_from_slice(data);
        Ok(ptr)
    }

    /// Free previously allocated WASM memory.
    pub(crate) fn free_bytes(&mut self, ptr: u32) -> OcctResult<()> {
        self.fn_free.call(&mut self.store, ptr)?;
        Ok(())
    }

    /// Read a byte slice from WASM memory.
    fn read_bytes(&self, ptr: u32, len: u32) -> OcctResult<Vec<u8>> {
        let mem = self.memory.data(&self.store);
        let start = ptr as usize;
        let end = start + len as usize;
        if end > mem.len() {
            core::hint::cold_path();
            return Err(OcctError::Memory("read out of bounds".to_owned()));
        }
        Ok(mem[start..end].to_vec())
    }

    /// Read a typed slice from WASM memory as `f32` values.
    fn read_f32_slice(&self, ptr: u32, count: u32) -> OcctResult<Vec<f32>> {
        let bytes = self.read_bytes(ptr, count * 4)?;
        Ok(bytes
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect())
    }

    /// Read a typed slice from WASM memory as `u32` values.
    fn read_u32_slice(&self, ptr: u32, count: u32) -> OcctResult<Vec<u32>> {
        let bytes = self.read_bytes(ptr, count * 4)?;
        Ok(bytes
            .chunks_exact(4)
            .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect())
    }

    /// Read a typed slice from WASM memory as `i32` values.
    fn read_i32_slice(&self, ptr: u32, count: u32) -> OcctResult<Vec<i32>> {
        let bytes = self.read_bytes(ptr, count * 4)?;
        Ok(bytes
            .chunks_exact(4)
            .map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect())
    }

    /// Read a typed slice from WASM memory as `f64` values.
    fn read_f64_slice(&self, ptr: u32, count: u32) -> OcctResult<Vec<f64>> {
        let bytes = self.read_bytes(ptr, count * 8)?;
        Ok(bytes
            .chunks_exact(8)
            .map(|c| f64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]))
            .collect())
    }

    // === Error handling ===

    /// Check if the WASM module has a pending error and return it.
    pub(crate) fn check_error(&mut self, operation: &str) -> OcctResult<()> {
        let has_error = self.fn_has_error.call(&mut self.store, ())?;
        if has_error != 0 {
            // Errors are the exception, not the norm — this branch runs after
            // every facade call. Hint to LLVM that it's cold so the happy path
            // stays tight in the instruction cache. (stabilized in Rust 1.95)
            core::hint::cold_path();
            return Err(self.read_last_error(operation));
        }
        Ok(())
    }

    /// The error of a call that failed in OCCT, or the trap that stopped the
    /// lookup of its message.
    #[cold]
    pub(crate) fn read_last_error(&mut self, operation: &str) -> OcctError {
        match self.last_error_message() {
            Ok(message) => OcctError::Operation {
                operation: operation.to_owned(),
                message: message.unwrap_or_else(|| "unknown error".to_owned()),
            },
            Err(trap) => trap,
        }
    }

    fn last_error_message(&mut self) -> OcctResult<Option<String>> {
        let ptr = self.fn_get_error.call(&mut self.store, ())?;
        let len = self.fn_get_error_len.call(&mut self.store, ())?;
        if ptr == 0 || len == 0 {
            return Ok(None);
        }
        let bytes = self.read_bytes(ptr as u32, len).ok();
        Ok(bytes.and_then(|b| String::from_utf8(b).ok()))
    }

    // === Result buffer readers ===

    /// Read a string result from the WASM string buffer.
    pub(crate) fn read_string_result(&mut self) -> OcctResult<String> {
        let bytes = self.read_bytes_result()?;
        String::from_utf8(bytes).map_err(|e| OcctError::Memory(e.to_string()))
    }

    /// Read a raw-bytes result (binary payloads such as STL).
    pub(crate) fn read_bytes_result(&mut self) -> OcctResult<Vec<u8>> {
        let ptr = self.fn_get_string_result.call(&mut self.store, ())?;
        let len = self.fn_get_string_result_len.call(&mut self.store, ())?;
        self.read_bytes(ptr as u32, len)
    }

    /// Read a `Vec<u32>` result.
    pub(crate) fn read_vec_u32_result(&mut self) -> OcctResult<Vec<u32>> {
        let ptr = self.fn_get_vec_u32_result.call(&mut self.store, ())?;
        let len = self.fn_get_vec_u32_result_len.call(&mut self.store, ())?;
        self.read_u32_slice(ptr as u32, len)
    }

    /// Read a `Vec<ShapeHandle>` result.
    pub(crate) fn read_vec_shape_result(&mut self) -> OcctResult<Vec<ShapeHandle>> {
        Ok(self
            .read_vec_u32_result()?
            .into_iter()
            .map(ShapeHandle)
            .collect())
    }

    /// Read a `Vec<f64>` result.
    pub(crate) fn read_vec_f64_result(&mut self) -> OcctResult<Vec<f64>> {
        let ptr = self.fn_get_vec_f64_result.call(&mut self.store, ())?;
        let len = self.fn_get_vec_f64_result_len.call(&mut self.store, ())?;
        self.read_f64_slice(ptr as u32, len)
    }

    /// Read a `Vec<i32>` result.
    pub(crate) fn read_vec_i32_result(&mut self) -> OcctResult<Vec<i32>> {
        let ptr = self.fn_get_vec_i32_result.call(&mut self.store, ())?;
        let len = self.fn_get_vec_i32_result_len.call(&mut self.store, ())?;
        self.read_i32_slice(ptr as u32, len)
    }

    pub(crate) fn read_ancestors_result(&mut self) -> OcctResult<IndexedAncestors> {
        let packed = self.read_vec_i32_result()?;
        split_ancestors(packed)
            .ok_or_else(|| OcctError::Memory("malformed ancestors result".to_string()))
    }

    /// Read a bounding box result.
    pub(crate) fn read_bbox_result(&mut self) -> OcctResult<BoundingBox> {
        Ok(BoundingBox {
            min: Vec3 {
                x: self.fn_get_bbox_xmin.call(&mut self.store, ())?,
                y: self.fn_get_bbox_ymin.call(&mut self.store, ())?,
                z: self.fn_get_bbox_zmin.call(&mut self.store, ())?,
            },
            max: Vec3 {
                x: self.fn_get_bbox_xmax.call(&mut self.store, ())?,
                y: self.fn_get_bbox_ymax.call(&mut self.store, ())?,
                z: self.fn_get_bbox_zmax.call(&mut self.store, ())?,
            },
        })
    }

    /// Read a mesh result.
    pub(crate) fn read_mesh_result(&mut self) -> OcctResult<Mesh> {
        let pos_ptr = self.fn_get_mesh_positions.call(&mut self.store, ())?;
        let pos_len = self.fn_get_mesh_positions_len.call(&mut self.store, ())?;
        let norm_ptr = self.fn_get_mesh_normals.call(&mut self.store, ())?;
        let norm_len = self.fn_get_mesh_normals_len.call(&mut self.store, ())?;
        let idx_ptr = self.fn_get_mesh_indices.call(&mut self.store, ())?;
        let idx_len = self.fn_get_mesh_indices_len.call(&mut self.store, ())?;
        let fg_ptr = self.fn_get_mesh_face_groups.call(&mut self.store, ())?;
        let fg_len = self.fn_get_mesh_face_groups_len.call(&mut self.store, ())?;
        let fgi_ptr = self
            .fn_get_mesh_face_groups_indexed
            .call(&mut self.store, ())?;
        let fgi_len = self
            .fn_get_mesh_face_groups_indexed_len
            .call(&mut self.store, ())?;

        Ok(Mesh {
            positions: self.read_f32_slice(pos_ptr as u32, pos_len as u32)?,
            normals: self.read_f32_slice(norm_ptr as u32, norm_len as u32)?,
            indices: self.read_u32_slice(idx_ptr as u32, idx_len as u32)?,
            face_groups: self.read_i32_slice(fg_ptr as u32, fg_len as u32)?,
            face_groups_indexed: self.read_i32_slice(fgi_ptr as u32, fgi_len as u32)?,
        })
    }

    /// Read a mesh batch result.
    pub(crate) fn read_mesh_batch_result(&mut self) -> OcctResult<MeshBatch> {
        let pos_ptr = self.fn_get_mesh_batch_positions.call(&mut self.store, ())?;
        let pos_len = self
            .fn_get_mesh_batch_positions_len
            .call(&mut self.store, ())?;
        let norm_ptr = self.fn_get_mesh_batch_normals.call(&mut self.store, ())?;
        let norm_len = self
            .fn_get_mesh_batch_normals_len
            .call(&mut self.store, ())?;
        let idx_ptr = self.fn_get_mesh_batch_indices.call(&mut self.store, ())?;
        let idx_len = self
            .fn_get_mesh_batch_indices_len
            .call(&mut self.store, ())?;
        let off_ptr = self
            .fn_get_mesh_batch_shape_offsets
            .call(&mut self.store, ())?;
        let shape_count = self
            .fn_get_mesh_batch_shape_count
            .call(&mut self.store, ())?;

        Ok(MeshBatch {
            positions: self.read_f32_slice(pos_ptr as u32, pos_len as u32)?,
            normals: self.read_f32_slice(norm_ptr as u32, norm_len as u32)?,
            indices: self.read_u32_slice(idx_ptr as u32, idx_len as u32)?,
            shape_offsets: self.read_i32_slice(off_ptr as u32, (shape_count * 4) as u32)?,
        })
    }

    /// Read an edge data result.
    pub(crate) fn read_edge_result(&mut self) -> OcctResult<EdgeData> {
        let pts_ptr = self.fn_get_edge_points.call(&mut self.store, ())?;
        let pts_len = self.fn_get_edge_points_len.call(&mut self.store, ())?;
        let grp_ptr = self.fn_get_edge_groups.call(&mut self.store, ())?;
        let grp_len = self.fn_get_edge_groups_len.call(&mut self.store, ())?;
        let grpi_ptr = self.fn_get_edge_groups_indexed.call(&mut self.store, ())?;
        let grpi_len = self
            .fn_get_edge_groups_indexed_len
            .call(&mut self.store, ())?;

        Ok(EdgeData {
            points: self.read_f32_slice(pts_ptr as u32, pts_len as u32)?,
            edge_groups: self.read_i32_slice(grp_ptr as u32, grp_len as u32)?,
            edge_groups_indexed: self.read_i32_slice(grpi_ptr as u32, grpi_len as u32)?,
        })
    }

    /// Read a NURBS curve data result.
    pub(crate) fn read_nurbs_result(&mut self) -> OcctResult<NurbsCurveData> {
        let degree = self.fn_get_nurbs_degree.call(&mut self.store, ())?;
        let rational = self.fn_get_nurbs_rational.call(&mut self.store, ())? != 0;
        let periodic = self.fn_get_nurbs_periodic.call(&mut self.store, ())? != 0;

        let knots_ptr = self.fn_get_nurbs_knots.call(&mut self.store, ())?;
        let knots_len = self.fn_get_nurbs_knots_len.call(&mut self.store, ())?;
        let mult_ptr = self.fn_get_nurbs_multiplicities.call(&mut self.store, ())?;
        let mult_len = self
            .fn_get_nurbs_multiplicities_len
            .call(&mut self.store, ())?;
        let poles_ptr = self.fn_get_nurbs_poles.call(&mut self.store, ())?;
        let poles_len = self.fn_get_nurbs_poles_len.call(&mut self.store, ())?;
        let weights_ptr = self.fn_get_nurbs_weights.call(&mut self.store, ())?;
        let weights_len = self.fn_get_nurbs_weights_len.call(&mut self.store, ())?;

        Ok(NurbsCurveData {
            degree,
            rational,
            periodic,
            knots: self.read_f64_slice(knots_ptr as u32, knots_len)?,
            multiplicities: self.read_i32_slice(mult_ptr as u32, mult_len)?,
            poles: self.read_f64_slice(poles_ptr as u32, poles_len)?,
            weights: self.read_f64_slice(weights_ptr as u32, weights_len)?,
        })
    }

    /// Read a curve geometry result.
    pub(crate) fn read_curve_result(&mut self) -> OcctResult<CurveData> {
        let kind_ptr = self.fn_get_curve_kind.call(&mut self.store, ())?;
        let kind_len = self.fn_get_curve_kind_len.call(&mut self.store, ())?;
        let kind = String::from_utf8(self.read_bytes(kind_ptr as u32, kind_len)?)
            .map_err(|e| OcctError::Memory(e.to_string()))?;
        let first = self.fn_get_curve_first.call(&mut self.store, ())?;
        let last = self.fn_get_curve_last.call(&mut self.store, ())?;
        let params_ptr = self.fn_get_curve_params.call(&mut self.store, ())?;
        let params_len = self.fn_get_curve_params_len.call(&mut self.store, ())?;
        let params = self.read_f64_slice(params_ptr as u32, params_len)?;
        let has_bspline = self.fn_get_curve_has_bspline.call(&mut self.store, ())? != 0;
        let bspline = if has_bspline {
            Some(self.read_nurbs_result()?)
        } else {
            None
        };
        Ok(CurveData {
            first,
            last,
            geometry: decode_curve_geometry(kind, &params, bspline)?,
        })
    }

    /// Read a surface geometry result.
    pub(crate) fn read_surface_result(&mut self) -> OcctResult<SurfaceData> {
        let kind_ptr = self.fn_get_surface_kind.call(&mut self.store, ())?;
        let kind_len = self.fn_get_surface_kind_len.call(&mut self.store, ())?;
        let kind = String::from_utf8(self.read_bytes(kind_ptr as u32, kind_len)?)
            .map_err(|e| OcctError::Memory(e.to_string()))?;
        let is_direct = self.fn_get_surface_is_direct.call(&mut self.store, ())? != 0;
        let params_ptr = self.fn_get_surface_params.call(&mut self.store, ())?;
        let params_len = self.fn_get_surface_params_len.call(&mut self.store, ())?;
        let params = self.read_f64_slice(params_ptr as u32, params_len)?;
        let has_bspline = self.fn_get_surface_has_bspline.call(&mut self.store, ())? != 0;
        let bspline = if has_bspline {
            Some(self.read_nurbs_surface()?)
        } else {
            None
        };
        decode_surface_data(kind, &params, is_direct, bspline)
    }

    fn read_nurbs_surface(&mut self) -> OcctResult<NurbsSurfaceData> {
        let knots_u_ptr = self.fn_get_surface_knots_u.call(&mut self.store, ())?;
        let knots_u_len = self.fn_get_surface_knots_u_len.call(&mut self.store, ())?;
        let knots_v_ptr = self.fn_get_surface_knots_v.call(&mut self.store, ())?;
        let knots_v_len = self.fn_get_surface_knots_v_len.call(&mut self.store, ())?;
        let mults_u_ptr = self
            .fn_get_surface_multiplicities_u
            .call(&mut self.store, ())?;
        let mults_u_len = self
            .fn_get_surface_multiplicities_u_len
            .call(&mut self.store, ())?;
        let mults_v_ptr = self
            .fn_get_surface_multiplicities_v
            .call(&mut self.store, ())?;
        let mults_v_len = self
            .fn_get_surface_multiplicities_v_len
            .call(&mut self.store, ())?;
        let poles_ptr = self.fn_get_surface_poles.call(&mut self.store, ())?;
        let poles_len = self.fn_get_surface_poles_len.call(&mut self.store, ())?;
        let weights_ptr = self.fn_get_surface_weights.call(&mut self.store, ())?;
        let weights_len = self.fn_get_surface_weights_len.call(&mut self.store, ())?;

        Ok(NurbsSurfaceData {
            degree_u: self.fn_get_surface_degree_u.call(&mut self.store, ())?,
            degree_v: self.fn_get_surface_degree_v.call(&mut self.store, ())?,
            nb_poles_u: self.fn_get_surface_nb_poles_u.call(&mut self.store, ())?,
            nb_poles_v: self.fn_get_surface_nb_poles_v.call(&mut self.store, ())?,
            periodic_u: self.fn_get_surface_periodic_u.call(&mut self.store, ())? != 0,
            periodic_v: self.fn_get_surface_periodic_v.call(&mut self.store, ())? != 0,
            knots_u: self.read_f64_slice(knots_u_ptr as u32, knots_u_len)?,
            knots_v: self.read_f64_slice(knots_v_ptr as u32, knots_v_len)?,
            multiplicities_u: self.read_i32_slice(mults_u_ptr as u32, mults_u_len)?,
            multiplicities_v: self.read_i32_slice(mults_v_ptr as u32, mults_v_len)?,
            poles: self.read_f64_slice(poles_ptr as u32, poles_len)?,
            weights: self.read_f64_slice(weights_ptr as u32, weights_len)?,
        })
    }

    /// Read an evolution data result.
    pub(crate) fn read_evolution_result(&mut self) -> OcctResult<EvolutionData> {
        let result_id = self.fn_get_evo_result_id.call(&mut self.store, ())?;
        let mod_ptr = self.fn_get_evo_modified.call(&mut self.store, ())?;
        let mod_len = self.fn_get_evo_modified_len.call(&mut self.store, ())?;
        let gen_ptr = self.fn_get_evo_generated.call(&mut self.store, ())?;
        let gen_len = self.fn_get_evo_generated_len.call(&mut self.store, ())?;
        let del_ptr = self.fn_get_evo_deleted.call(&mut self.store, ())?;
        let del_len = self.fn_get_evo_deleted_len.call(&mut self.store, ())?;
        let edge_mod_ptr = self.fn_get_evo_edge_modified.call(&mut self.store, ())?;
        let edge_mod_len = self
            .fn_get_evo_edge_modified_len
            .call(&mut self.store, ())?;
        let edge_gen_ptr = self.fn_get_evo_edge_generated.call(&mut self.store, ())?;
        let edge_gen_len = self
            .fn_get_evo_edge_generated_len
            .call(&mut self.store, ())?;
        let edge_del_ptr = self.fn_get_evo_edge_deleted.call(&mut self.store, ())?;
        let edge_del_len = self.fn_get_evo_edge_deleted_len.call(&mut self.store, ())?;
        let first_ptr = self.fn_get_evo_first_shape.call(&mut self.store, ())?;
        let first_len = self.fn_get_evo_first_shape_len.call(&mut self.store, ())?;
        let last_ptr = self.fn_get_evo_last_shape.call(&mut self.store, ())?;
        let last_len = self.fn_get_evo_last_shape_len.call(&mut self.store, ())?;
        let spine_ptr = self.fn_get_evo_spine_generated.call(&mut self.store, ())?;
        let spine_len = self
            .fn_get_evo_spine_generated_len
            .call(&mut self.store, ())?;

        Ok(EvolutionData {
            result_id,
            modified: self.read_i32_slice(mod_ptr as u32, mod_len)?,
            generated: self.read_i32_slice(gen_ptr as u32, gen_len)?,
            deleted: self.read_i32_slice(del_ptr as u32, del_len)?,
            edge_modified: self.read_i32_slice(edge_mod_ptr as u32, edge_mod_len)?,
            edge_generated: self.read_i32_slice(edge_gen_ptr as u32, edge_gen_len)?,
            edge_deleted: self.read_i32_slice(edge_del_ptr as u32, edge_del_len)?,
            first_shape: self.read_i32_slice(first_ptr as u32, first_len)?,
            last_shape: self.read_i32_slice(last_ptr as u32, last_len)?,
            spine_generated: self.read_i32_slice(spine_ptr as u32, spine_len)?,
        })
    }

    /// Read a projection data result.
    pub(crate) fn read_projection_result(&mut self) -> OcctResult<ProjectionData> {
        Ok(ProjectionData {
            visible_outline: ShapeHandle(
                self.fn_get_proj_visible_outline.call(&mut self.store, ())?,
            ),
            visible_smooth: ShapeHandle(self.fn_get_proj_visible_smooth.call(&mut self.store, ())?),
            visible_sharp: ShapeHandle(self.fn_get_proj_visible_sharp.call(&mut self.store, ())?),
            hidden_outline: ShapeHandle(self.fn_get_proj_hidden_outline.call(&mut self.store, ())?),
            hidden_smooth: ShapeHandle(self.fn_get_proj_hidden_smooth.call(&mut self.store, ())?),
            hidden_sharp: ShapeHandle(self.fn_get_proj_hidden_sharp.call(&mut self.store, ())?),
        })
    }

    /// Read a label info result.
    pub(crate) fn read_label_info_result(&mut self) -> OcctResult<LabelInfo> {
        let label_id = self.fn_get_label_info_label_id.call(&mut self.store, ())?;
        let name_ptr = self.fn_get_label_info_name.call(&mut self.store, ())?;
        let name_len = self.fn_get_label_info_name_len.call(&mut self.store, ())?;
        let name_bytes = self.read_bytes(name_ptr as u32, name_len)?;
        let name = String::from_utf8(name_bytes).map_err(|e| OcctError::Memory(e.to_string()))?;

        Ok(LabelInfo {
            label_id,
            name,
            has_color: self.fn_get_label_info_has_color.call(&mut self.store, ())? != 0,
            r: self.fn_get_label_info_r.call(&mut self.store, ())?,
            g: self.fn_get_label_info_g.call(&mut self.store, ())?,
            b: self.fn_get_label_info_b.call(&mut self.store, ())?,
            is_assembly: self
                .fn_get_label_info_is_assembly
                .call(&mut self.store, ())?
                != 0,
            is_component: self
                .fn_get_label_info_is_component
                .call(&mut self.store, ())?
                != 0,
            shape_id: self.fn_get_label_info_shape_id.call(&mut self.store, ())?,
        })
    }
}

impl Drop for OcctKernel {
    fn drop(&mut self) {
        // Best-effort cleanup
        if let Ok(destroy) = self
            .instance
            .get_typed_func::<(), ()>(&mut self.store, "occt_destroy")
        {
            let _ = destroy.call(&mut self.store, ());
        }
    }
}

/// Decompress the embedded brotli-compressed WASM binary.
fn decompress_wasm() -> OcctResult<Vec<u8>> {
    let mut output = Vec::new();
    let mut input: &[u8] = WASM_BINARY;
    brotli::BrotliDecompress(&mut input, &mut output)
        .map_err(|e| OcctError::Memory(format!("brotli decompression failed: {e}")))?;
    Ok(output)
}

const fn vec3(v: [f64; 3]) -> Vec3 {
    Vec3 {
        x: v[0],
        y: v[1],
        z: v[2],
    }
}

/// Splits the facade's `[n, n + 1 offsets, values]` list.
fn split_ancestors(mut packed: Vec<i32>) -> Option<IndexedAncestors> {
    let end_of_offsets = usize::try_from(*packed.first()?).ok()?.checked_add(2)?;
    if end_of_offsets > packed.len() {
        return None;
    }
    let values = packed.split_off(end_of_offsets);
    packed.remove(0);
    Some(IndexedAncestors {
        offsets: packed,
        values,
    })
}

fn malformed(kind: &str) -> OcctError {
    OcctError::Memory(format!("malformed {kind} geometry result"))
}

fn decode_curve_geometry(
    kind: String,
    params: &[f64],
    bspline: Option<NurbsCurveData>,
) -> OcctResult<CurveGeometry> {
    let frame = |p: &[f64]| -> Option<(Vec3, Vec3, Vec3)> {
        let &[lx, ly, lz, ax, ay, az, xx, xy, xz, ..] = p else {
            return None;
        };
        Some((vec3([lx, ly, lz]), vec3([ax, ay, az]), vec3([xx, xy, xz])))
    };
    let geometry = match kind.as_str() {
        "line" => {
            let &[px, py, pz, dx, dy, dz] = params else {
                return Err(malformed(&kind));
            };
            CurveGeometry::Line {
                point: vec3([px, py, pz]),
                direction: vec3([dx, dy, dz]),
            }
        }
        "circle" => {
            let ((center, axis, x_direction), Some(&radius)) = (
                frame(params).ok_or_else(|| malformed(&kind))?,
                params.get(9),
            ) else {
                return Err(malformed(&kind));
            };
            CurveGeometry::Circle {
                center,
                axis,
                x_direction,
                radius,
            }
        }
        "ellipse" | "hyperbola" => {
            let ((center, axis, major_direction), Some(&major_radius), Some(&minor_radius)) = (
                frame(params).ok_or_else(|| malformed(&kind))?,
                params.get(9),
                params.get(10),
            ) else {
                return Err(malformed(&kind));
            };
            if kind == "ellipse" {
                CurveGeometry::Ellipse {
                    center,
                    axis,
                    major_direction,
                    major_radius,
                    minor_radius,
                }
            } else {
                CurveGeometry::Hyperbola {
                    center,
                    axis,
                    major_direction,
                    major_radius,
                    minor_radius,
                }
            }
        }
        "parabola" => {
            let ((vertex, axis, x_direction), Some(&focal)) = (
                frame(params).ok_or_else(|| malformed(&kind))?,
                params.get(9),
            ) else {
                return Err(malformed(&kind));
            };
            CurveGeometry::Parabola {
                vertex,
                axis,
                x_direction,
                focal,
            }
        }
        "bspline" => CurveGeometry::BSpline(bspline.ok_or_else(|| malformed(&kind))?),
        _ => CurveGeometry::Other { kind, bspline },
    };
    Ok(geometry)
}

fn decode_surface_data(
    kind: String,
    params: &[f64],
    is_direct: bool,
    bspline: Option<NurbsSurfaceData>,
) -> OcctResult<SurfaceData> {
    let frame = || -> OcctResult<SurfaceFrame> {
        let &[lx, ly, lz, ax, ay, az, xx, xy, xz, ..] = params else {
            return Err(malformed(&kind));
        };
        Ok(SurfaceFrame {
            location: vec3([lx, ly, lz]),
            axis: vec3([ax, ay, az]),
            x_direction: vec3([xx, xy, xz]),
            is_direct,
        })
    };
    let value =
        |at: usize| -> OcctResult<f64> { params.get(at).copied().ok_or_else(|| malformed(&kind)) };
    let data = match kind.as_str() {
        "plane" => SurfaceData::Plane(frame()?),
        "cylinder" => SurfaceData::Cylinder {
            frame: frame()?,
            radius: value(9)?,
        },
        "cone" => SurfaceData::Cone {
            frame: frame()?,
            ref_radius: value(9)?,
            semi_angle: value(10)?,
        },
        "sphere" => SurfaceData::Sphere {
            frame: frame()?,
            radius: value(9)?,
        },
        "torus" => SurfaceData::Torus {
            frame: frame()?,
            major_radius: value(9)?,
            minor_radius: value(10)?,
        },
        "bspline" => SurfaceData::BSpline(bspline.ok_or_else(|| malformed(&kind))?),
        _ => SurfaceData::Other { kind, bspline },
    };
    Ok(data)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn a_deadline_that_passes_during_the_error_lookup_is_an_interruption() {
        if cfg!(debug_assertions) || WASM_BINARY.len() < 1024 {
            assert!(
                std::env::var_os("OCCT_WASM_REQUIRE_KERNEL").is_none(),
                "OCCT_WASM_REQUIRE_KERNEL needs a release build with the real kernel"
            );
            return;
        }
        let mut config = OcctKernel::engine_config();
        config.epoch_interruption(true);
        let engine = Engine::new(&config).unwrap();
        let mut kernel = OcctKernel::from_module(&OcctKernel::compile(&engine).unwrap()).unwrap();
        assert!(matches!(
            kernel.read_last_error("fuse"),
            OcctError::Operation { .. }
        ));
        kernel.set_epoch_deadline(1);
        engine.increment_epoch();
        assert!(matches!(
            kernel.read_last_error("fuse"),
            OcctError::Interrupted
        ));
    }
}
