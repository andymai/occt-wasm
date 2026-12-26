//! Integration tests for the occt-wasm Rust crate.
//!
//! These tests require a real WASI WASM binary at `crate/src/occt-wasm.wasm.br`.
//! They are skipped (not failed) when the binary is a placeholder or the build
//! is debug, unless `OCCT_WASM_REQUIRE_KERNEL` is set, which CI does so that a
//! skip cannot pass for a green run.
//!
//! To run: `cargo test --release -p occt-wasm --test integration`

#![allow(clippy::unwrap_used, clippy::panic)]

use std::sync::OnceLock;

use occt_wasm::wasmtime::{Engine, Module, ResourceLimiter, StoreLimitsBuilder};
use occt_wasm::{
    CurveGeometry, DocumentHandle, OcctError, OcctKernel, ShapeHandle, SurfaceData, Vec3,
};

/// The embedded module, compiled once for the whole test binary: compiling
/// takes seconds and over a gigabyte per copy, instantiating about a
/// millisecond. Returns None if the embedded WASM is a placeholder or if
/// running in debug mode (WASM compilation is ~100x slower in debug).
fn shared_module() -> Option<&'static Module> {
    static MODULE: OnceLock<Result<Module, String>> = OnceLock::new();
    if cfg!(debug_assertions) {
        assert!(
            !kernel_required(),
            "OCCT_WASM_REQUIRE_KERNEL needs a release build: `cargo test --release`"
        );
        eprintln!(
            "Skipping test: WASM compilation too slow in debug mode. Use `cargo test --release`."
        );
        return None;
    }
    let compiled = MODULE.get_or_init(|| {
        let engine = Engine::new(&OcctKernel::engine_config()).map_err(|e| e.to_string())?;
        OcctKernel::compile(&engine).map_err(|e| e.to_string())
    });
    match compiled {
        Ok(module) => Some(module),
        Err(msg) => skip_placeholder(msg),
    }
}

/// Try to create a kernel from [`shared_module`], with the same skip rules.
fn try_kernel() -> Option<OcctKernel> {
    match OcctKernel::from_module(shared_module()?) {
        Ok(k) => Some(k),
        Err(e) => skip_placeholder(&e.to_string()),
    }
}

fn kernel_required() -> bool {
    std::env::var_os("OCCT_WASM_REQUIRE_KERNEL").is_some()
}

fn skip_placeholder<T>(msg: &str) -> Option<T> {
    // Placeholder WASM is too small to be a real module
    if !kernel_required()
        && (msg.contains("not enough bytes")
            || msg.contains("unknown import")
            || msg.contains("occt_init")
            || msg.contains("no memory export"))
    {
        eprintln!(
            "Skipping test: WASM binary is a placeholder. Run `cargo xtask build-wasi` first."
        );
        None
    } else {
        panic!("Unexpected kernel init error: {msg}");
    }
}

#[test]
fn kernel_init_and_drop() {
    let Some(_kernel) = try_kernel() else { return };
    // Kernel initializes and drops cleanly
}

#[test]
fn new_compiles_its_own_module() {
    if shared_module().is_none() {
        return;
    }
    let mut kernel = OcctKernel::new().unwrap();
    let shape = kernel.make_box(1.0, 2.0, 3.0).unwrap();
    assert!((kernel.get_volume(shape).unwrap() - 6.0).abs() < 1e-9);
}

#[test]
fn one_module_serves_independent_kernels() {
    let Some(module) = shared_module() else {
        return;
    };
    let mut a = OcctKernel::from_module(module).unwrap();
    let mut b = OcctKernel::from_module(module).unwrap();
    let in_a = a.make_box(1.0, 2.0, 3.0).unwrap();
    let in_b = b.make_box(2.0, 2.0, 2.0).unwrap();
    // Each kernel has its own memory, so the same arena slot holds different shapes.
    assert_eq!(in_a, in_b);
    a.release(in_a).unwrap();
    assert!((b.get_volume(in_b).unwrap() - 8.0).abs() < 1e-9);
}

#[test]
#[allow(unsafe_code)]
fn serialized_module_instantiates() {
    let Some(module) = shared_module() else {
        return;
    };
    let bytes = module.serialize().unwrap();
    let engine = Engine::new(&OcctKernel::engine_config()).unwrap();
    // SAFETY: the bytes come from `Module::serialize` in this process, on an
    // engine with the same configuration.
    let restored = unsafe { Module::deserialize(&engine, &bytes) }.unwrap();
    let mut kernel = OcctKernel::from_module(&restored).unwrap();
    let shape = kernel.make_box(1.0, 2.0, 3.0).unwrap();
    assert!((kernel.get_volume(shape).unwrap() - 6.0).abs() < 1e-9);
}

#[test]
fn memory_limit_below_initial_memory_fails_instantiation() {
    let Some(module) = shared_module() else {
        return;
    };
    let limits = StoreLimitsBuilder::new().memory_size(64 << 20).build();
    match OcctKernel::from_module_with_limiter(module, limits) {
        Err(OcctError::MemoryLimit { current, requested }) => {
            assert_eq!(current, 0);
            assert_eq!(requested, 128 << 20);
        }
        Err(e) => panic!("expected a memory limit error, got {e:?}"),
        Ok(_) => panic!("a 64 MiB cap should not fit the module's 128 MiB of initial memory"),
    }
}

#[test]
fn memory_limit_stops_the_call_that_exceeds_it() {
    let Some(module) = shared_module() else {
        return;
    };
    let cap = 160 << 20;
    let limits = StoreLimitsBuilder::new().memory_size(cap).build();
    let mut kernel = OcctKernel::from_module_with_limiter(module, limits).unwrap();
    let sphere = kernel.make_sphere(10.0).unwrap();
    match kernel.tessellate(sphere, 0.0005, 0.01) {
        Err(OcctError::MemoryLimit { current, requested }) => {
            assert!(
                current <= cap && requested > cap,
                "{current} -> {requested}"
            );
        }
        Err(e) => panic!("expected a memory limit error, got {e:?}"),
        Ok(mesh) => panic!("{} triangles fit under the cap", mesh.indices.len() / 3),
    }
}

/// Moves the epoch when the guest asks for memory, so always during a call.
struct TickOnGrowth(Engine);

impl ResourceLimiter for TickOnGrowth {
    fn memory_growing(
        &mut self,
        current: usize,
        _desired: usize,
        _maximum: Option<usize>,
    ) -> occt_wasm::wasmtime::Result<bool> {
        if current > 0 {
            self.0.increment_epoch();
        }
        Ok(true)
    }

    fn table_growing(
        &mut self,
        _current: usize,
        _desired: usize,
        _maximum: Option<usize>,
    ) -> occt_wasm::wasmtime::Result<bool> {
        Ok(true)
    }
}

/// Compiles a module of its own, because epoch checks are part of the
/// generated code and [`shared_module`] has none.
#[test]
fn epoch_deadline_stops_a_call() {
    if shared_module().is_none() {
        return;
    }
    let mut config = OcctKernel::engine_config();
    config.epoch_interruption(true);
    let engine = Engine::new(&config).unwrap();
    let module = OcctKernel::compile(&engine).unwrap();
    engine.increment_epoch();

    let mut unlimited = OcctKernel::from_module(&module).unwrap();
    let shape = unlimited.make_box(1.0, 2.0, 3.0).unwrap();
    engine.increment_epoch();
    assert!((unlimited.get_volume(shape).unwrap() - 6.0).abs() < 1e-9);

    let mut kernel =
        OcctKernel::from_module_with_limiter(&module, TickOnGrowth(engine.clone())).unwrap();
    let sphere = kernel.make_sphere(10.0).unwrap();
    kernel.set_epoch_deadline(1);
    match kernel.tessellate(sphere, 0.0005, 0.01) {
        Err(OcctError::Interrupted) => {}
        Err(e) => panic!("expected an interruption, got {e:?}"),
        Ok(mesh) => panic!("{} triangles past the deadline", mesh.indices.len() / 3),
    }

    unlimited.set_epoch_deadline(1);
    unlimited.set_epoch_deadline(u64::MAX);
    engine.increment_epoch();
    assert!((unlimited.get_volume(shape).unwrap() - 6.0).abs() < 1e-9);
}

#[test]
fn make_box() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let shape = kernel.make_box(10.0, 20.0, 30.0).unwrap();
    assert!(shape.id() > 0);
}

#[test]
fn box_volume() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let shape = kernel.make_box(10.0, 20.0, 30.0).unwrap();
    let vol = kernel.get_volume(shape).unwrap();
    assert!((vol - 6000.0).abs() < 1.0, "expected ~6000, got {vol}");
}

#[test]
fn fuse_two_boxes() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let a = kernel.make_box(10.0, 10.0, 10.0).unwrap();
    let b = kernel.make_box(10.0, 10.0, 10.0).unwrap();
    let result = kernel.fuse(a, b).unwrap();
    let vol = kernel.get_volume(result).unwrap();
    // Fuse of identical boxes at origin = same volume (overlapping)
    assert!((vol - 1000.0).abs() < 1.0, "expected ~1000, got {vol}");
}

#[test]
fn cut_operation() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let box_shape = kernel.make_box(20.0, 20.0, 20.0).unwrap();
    let sphere = kernel.make_sphere(5.0).unwrap();
    let result = kernel.cut(box_shape, sphere).unwrap();
    let vol = kernel.get_volume(result).unwrap();
    // Box volume - sphere volume (partially inside)
    assert!(vol > 0.0 && vol < 8000.0, "unexpected volume: {vol}");
}

#[test]
fn bounding_box() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let shape = kernel.make_box(10.0, 20.0, 30.0).unwrap();
    let bbox = kernel.get_bounding_box(shape, true).unwrap();
    assert!((bbox.min.x).abs() < 0.01);
    assert!((bbox.min.y).abs() < 0.01);
    assert!((bbox.min.z).abs() < 0.01);
    assert!((bbox.max.x - 10.0).abs() < 0.01);
    assert!((bbox.max.y - 20.0).abs() < 0.01);
    assert!((bbox.max.z - 30.0).abs() < 0.01);
}

#[test]
fn bounding_box_loose_contains_precise() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let shape = kernel.make_box(10.0, 20.0, 30.0).unwrap();
    let bbox = kernel.get_bounding_box_loose(shape, false).unwrap();
    assert!((bbox.min.x).abs() < 0.01);
    assert!((bbox.max.x - 10.0).abs() < 0.01);
    assert!((bbox.max.z - 30.0).abs() < 0.01);

    let cyl = kernel.make_cylinder(5.0, 10.0).unwrap();
    let precise = kernel.get_bounding_box(cyl, false).unwrap();
    let loose = kernel.get_bounding_box_loose(cyl, false).unwrap();
    assert!(loose.min.x <= precise.min.x && loose.max.x >= precise.max.x);
    assert!(loose.min.y <= precise.min.y && loose.max.y >= precise.max.y);
    assert!(loose.min.z <= precise.min.z && loose.max.z >= precise.max.z);
    assert!((loose.max.z - 10.0).abs() < 0.01);
}

#[test]
fn tessellate_box() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let shape = kernel.make_box(10.0, 10.0, 10.0).unwrap();
    let mesh = kernel.tessellate(shape, 0.1, 0.5).unwrap();
    // A box has at least 8 vertices and 12 triangles
    assert!(
        mesh.positions.len() >= 24,
        "expected at least 24 position floats, got {}",
        mesh.positions.len()
    );
    assert!(
        mesh.indices.len() >= 36,
        "expected at least 36 index values, got {}",
        mesh.indices.len()
    );
    assert_eq!(mesh.positions.len(), mesh.normals.len());
}

/// The bound the hashes in mesh and wireframe groups are taken with.
const GROUP_HASH_BOUND: i32 = i32::MAX;

fn assert_distinct(hashes: &[i32]) {
    let mut sorted = hashes.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), hashes.len(), "two sub-shapes share a hash");
}

#[test]
fn mesh_face_groups_indexed() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let shape = kernel.make_box(10.0, 20.0, 30.0).unwrap();
    let mesh = kernel.mesh_shape(shape, 0.1, 0.5).unwrap();
    let hashes = kernel
        .sub_shape_hashes(shape, "face", GROUP_HASH_BOUND)
        .unwrap();
    assert_distinct(&hashes);

    let groups: Vec<&[i32]> = mesh.face_groups.chunks_exact(3).collect();
    assert_eq!(groups.len(), 6, "one group per face of the box");
    assert_eq!(
        mesh.face_groups_indexed.len(),
        groups.len(),
        "one position per face group"
    );
    for (g, (group, &position)) in groups.iter().zip(&mesh.face_groups_indexed).enumerate() {
        assert_eq!(
            hashes[usize::try_from(position).unwrap()],
            group[2],
            "group {g}: the face at its position has its hash"
        );
    }
}

#[test]
fn wireframe_edge_groups_indexed() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    // A sphere's poles are degenerate edges, which the wireframe does not draw.
    let sphere = kernel.make_sphere(10.0).unwrap();
    let drawn = kernel.wireframe(sphere, 0.1, 0).unwrap();
    let hashes = kernel
        .sub_shape_hashes(sphere, "edge", GROUP_HASH_BOUND)
        .unwrap();
    assert_distinct(&hashes);

    let groups: Vec<&[i32]> = drawn.edge_groups.chunks_exact(3).collect();
    assert!(groups.len() < hashes.len(), "the poles have no group");
    assert_eq!(
        drawn.edge_groups_indexed.len(),
        groups.len(),
        "one position per edge group"
    );
    for (g, (group, &position)) in groups.iter().zip(&drawn.edge_groups_indexed).enumerate() {
        assert_eq!(
            hashes[usize::try_from(position).unwrap()],
            group[2],
            "group {g}: the edge at its position has its hash"
        );
    }
    // A drawn edge comes after a skipped one, so a group's index is not its position.
    let in_group_order: Vec<i32> = (0..).take(groups.len()).collect();
    assert_ne!(drawn.edge_groups_indexed, in_group_order);
}

#[test]
fn sub_shapes_indexed_places_a_part_in_a_shape() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let shape = kernel.make_box(10.0, 20.0, 30.0).unwrap();
    let faces = kernel.get_sub_shapes(shape, "face").unwrap();
    let third = kernel.sub_shapes_indexed(shape, faces[3], "face").unwrap();
    assert_eq!(third, [3]);

    let stranger = kernel.make_sphere(1.0).unwrap();
    let absent = kernel.sub_shapes_indexed(shape, stranger, "face").unwrap();
    assert_eq!(absent, [-1]);
}

#[test]
fn ancestors_indexed_names_the_two_faces_at_each_box_edge() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let shape = kernel.make_box(10.0, 20.0, 30.0).unwrap();
    let ancestors = kernel.ancestors_indexed(shape, "edge", "face").unwrap();
    let two_each: Vec<i32> = (0..=12).map(|edge| edge * 2).collect();
    assert_eq!(ancestors.offsets, two_each);
    assert_eq!(ancestors.values.len(), 24);
    for pair in ancestors.values.chunks_exact(2) {
        assert!(0 <= pair[0] && pair[0] < pair[1] && pair[1] < 6, "{pair:?}");
    }
    assert!(kernel.ancestors_indexed(shape, "face", "edge").is_err());
}

#[test]
fn a_failed_mesh_call_leaves_the_result_buffers_sound() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let shape = kernel.make_sphere(10.0).unwrap();
    let released = kernel.make_box(1.0, 1.0, 1.0).unwrap();
    kernel.release(released).unwrap();

    // Each round reads, fails, and allocates again: a buffer freed twice shows up
    // as a trap or as one block handed to two results.
    for _ in 0..4 {
        let mesh = kernel.mesh_shape(shape, 0.1, 0.5).unwrap();
        assert!(kernel.mesh_shape(released, 0.1, 0.5).is_err());
        assert_eq!(
            kernel.mesh_shape(shape, 0.1, 0.5).unwrap().positions,
            mesh.positions
        );

        let edges = kernel.wireframe(shape, 0.1, 0).unwrap();
        assert!(kernel.wireframe(released, 0.1, 0).is_err());
        assert_eq!(
            kernel.wireframe(shape, 0.1, 0).unwrap().points,
            edges.points
        );

        let batch = kernel.mesh_batch(&[shape], 0.1, 0.5).unwrap();
        assert!(kernel.mesh_batch(&[released], 0.1, 0.5).is_err());
        assert_eq!(
            kernel.mesh_batch(&[shape], 0.1, 0.5).unwrap().positions,
            batch.positions
        );
    }
}

#[test]
fn step_roundtrip() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let shape = kernel.make_box(10.0, 20.0, 30.0).unwrap();
    let step_data = kernel.export_step(shape).unwrap();
    assert!(step_data.contains("STEP"), "expected STEP format data");

    let imported = kernel.import_step(&step_data).unwrap();
    let vol = kernel.get_volume(imported).unwrap();
    assert!(
        (vol - 6000.0).abs() < 1.0,
        "roundtrip volume mismatch: {vol}"
    );
}

#[test]
fn brep_binary_roundtrip() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let shape = kernel.make_box(10.0, 20.0, 30.0).unwrap();
    let bytes = kernel.to_brep_binary(shape).unwrap();
    let restored = kernel.from_brep_binary(&bytes).unwrap();
    assert!((kernel.get_volume(restored).unwrap() - 6000.0).abs() < 1e-6);
    assert!(kernel.from_brep_binary(b"not a brep").is_err());
}

#[test]
fn an_error_without_text_from_occt_still_says_what_failed() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let error = kernel.make_box(0.0, 1.0, 1.0).unwrap_err();
    let OcctError::Operation { message, .. } = &error else {
        panic!("expected an operation error, got {error}");
    };
    assert!(
        message.contains("makeBox: Standard_DomainError"),
        "{message}"
    );
}

#[test]
fn stl_binary_roundtrip() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let shape = kernel.make_box(10.0, 20.0, 30.0).unwrap();
    let bytes = kernel.export_stl_binary(shape, 0.5).unwrap();
    let triangles = u32::from_le_bytes(bytes[80..84].try_into().unwrap()) as usize;
    assert_eq!(triangles, 12);
    assert_eq!(bytes.len(), 84 + triangles * 50);
    for facet in bytes[84..].chunks_exact(50) {
        let mut normal: Vec<f32> = facet[..12]
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes(c.try_into().unwrap()).abs())
            .collect();
        normal.sort_by(f32::total_cmp);
        assert_eq!(normal, [0.0, 0.0, 1.0], "facet normal bytes must survive");
    }

    let imported = kernel.import_stl_binary(&bytes).unwrap();
    let bbox = kernel.get_bounding_box(imported, false).unwrap();
    assert!((bbox.max.x - 10.0).abs() < 1e-3, "bbox: {bbox:?}");
    assert!((bbox.max.y - 20.0).abs() < 1e-3, "bbox: {bbox:?}");
    assert!((bbox.max.z - 30.0).abs() < 1e-3, "bbox: {bbox:?}");
}

#[test]
fn make_cylinder_and_query() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let cyl = kernel.make_cylinder(5.0, 10.0).unwrap();
    let vol = kernel.get_volume(cyl).unwrap();
    let expected = std::f64::consts::PI * 25.0 * 10.0;
    assert!(
        (vol - expected).abs() < 1.0,
        "expected ~{expected:.0}, got {vol}"
    );
}

#[test]
fn make_sphere_surface_area() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let sphere = kernel.make_sphere(5.0).unwrap();
    let area = kernel.get_surface_area(sphere).unwrap();
    let expected = 4.0 * std::f64::consts::PI * 25.0;
    assert!(
        (area - expected).abs() < 1.0,
        "expected ~{expected:.0}, got {area}"
    );
}

#[test]
fn release_shape() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let shape = kernel.make_box(1.0, 1.0, 1.0).unwrap();
    kernel.release(shape).unwrap();
    // After release, the handle is invalid
}

#[test]
fn get_shape_type() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let shape = kernel.make_box(10.0, 10.0, 10.0).unwrap();
    let shape_type = kernel.get_shape_type(shape).unwrap();
    assert_eq!(shape_type, "solid", "box should be a solid");
}

#[test]
fn get_sub_shapes() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let shape = kernel.make_box(10.0, 10.0, 10.0).unwrap();
    let faces = kernel.get_sub_shapes(shape, "face").unwrap();
    assert_eq!(faces.len(), 6, "box should have 6 faces");
}

#[test]
fn sub_shape_count_and_hashes() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let shape = kernel.make_box(10.0, 10.0, 10.0).unwrap();
    assert_eq!(kernel.sub_shape_count(shape, "face").unwrap(), 6);
    let hashes = kernel.sub_shape_hashes(shape, "face", 1_000_000).unwrap();
    assert_eq!(hashes.len(), 6, "one hash per face, no handles allocated");
}

#[test]
fn checkpoint_release_since() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let _keep = kernel.make_box(1.0, 1.0, 1.0).unwrap();
    let mark = kernel.checkpoint().unwrap();
    let _a = kernel.make_box(2.0, 2.0, 2.0).unwrap();
    let _b = kernel.make_box(3.0, 3.0, 3.0).unwrap();
    assert_eq!(kernel.get_shape_count().unwrap(), 3);
    kernel.release_since(mark).unwrap();
    // Only the pre-checkpoint handle survives.
    assert_eq!(kernel.get_shape_count().unwrap(), 1);
}

#[test]
fn extrude_rectangle() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let rect = kernel.make_rectangle(10.0, 20.0).unwrap();
    let solid = kernel.extrude(rect, 0.0, 0.0, 5.0).unwrap();
    let vol = kernel.get_volume(solid).unwrap();
    assert!(
        (vol - 1000.0).abs() < 1.0,
        "expected 10*20*5=1000, got {vol}"
    );
}

#[test]
fn sweep_oriented_auxiliary_keeps_planes_exact() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let corners = [
        (-2.0, -2.0),
        (2.0, -2.0),
        (2.0, 2.0),
        (-2.0, 2.0),
        (-2.0, -2.0),
    ];
    let profile_edges: Vec<_> = corners
        .windows(2)
        .map(|w| {
            kernel
                .make_line_edge(w[0].0, w[0].1, 0.0, w[1].0, w[1].1, 0.0)
                .unwrap()
        })
        .collect();
    let profile = kernel.make_wire(&profile_edges).unwrap();
    let spine_edge = kernel
        .make_line_edge(0.0, 0.0, 0.0, 0.0, 0.0, 20.0)
        .unwrap();
    let spine = kernel.make_wire(&[spine_edge]).unwrap();
    let guide_edge = kernel
        .make_line_edge(5.0, 0.0, 0.0, 5.0, 0.0, 20.0)
        .unwrap();
    let guide = kernel.make_wire(&[guide_edge]).unwrap();

    let solid = kernel
        .sweep_oriented(
            profile, spine, 3, 0.0, 0.0, 1.0, guide, false, 0, 0.0, 0.0, 0.0,
        )
        .unwrap();
    let vol = kernel.get_volume(solid).unwrap().abs();
    assert!((vol - 320.0).abs() < 1e-6, "expected 4*4*20=320, got {vol}");
}

#[test]
fn helix_handedness_mirrors_across_the_axis_plane() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    // One turn: pitch 5, height 5, radius 3 about +Z through the origin.
    let mut quarter_turn = |left_handed: bool| {
        let wire = kernel
            .make_helix_wire_handed(0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 5.0, 5.0, 3.0, left_handed)
            .unwrap();
        let range = kernel.curve_parameters(wire).unwrap();
        let param = range[0] + (range[1] - range[0]) / 4.0;
        kernel.curve_point_at_param(wire, param).unwrap()
    };
    let right = quarter_turn(false);
    let left = quarter_turn(true);

    assert!(
        (right[1] - 3.0).abs() < 1e-6,
        "right-handed quarter turn should reach +Y, got {right:?}"
    );
    assert!(
        (left[1] + 3.0).abs() < 1e-6,
        "left-handed quarter turn should reach -Y, got {left:?}"
    );
    assert!((left[0] - right[0]).abs() < 1e-6);
    assert!((left[2] - right[2]).abs() < 1e-6);
}

/// An XCAF document with a named, coloured housing and one gear component.
fn housing_with_gear(kernel: &mut OcctKernel) -> (DocumentHandle, i32, i32) {
    let doc = kernel.xcaf_new_document().unwrap();
    let housing = kernel.make_box(20.0, 20.0, 20.0).unwrap();
    let gear = kernel.make_cylinder(5.0, 10.0).unwrap();
    let root = kernel.xcaf_add_shape(doc, housing).unwrap();
    kernel.xcaf_set_name(doc, root, "housing").unwrap();
    kernel.xcaf_set_color(doc, root, 0.8, 0.2, 0.1).unwrap();
    let comp = kernel
        .xcaf_add_component(doc, root, gear, 10.0, 0.0, 5.0, 0.0, 0.0, 0.0)
        .unwrap();
    kernel.xcaf_set_name(doc, comp, "gear-1").unwrap();
    (doc, root, comp)
}

#[test]
fn xcaf_document_assembly() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let (doc, _, comp) = housing_with_gear(&mut kernel);

    let info = kernel.xcaf_get_label_info(doc, comp).unwrap();
    assert!(info.is_component);
    assert_eq!(info.name, "gear-1");
    let proto = kernel.xcaf_get_referred_label(doc, comp).unwrap();
    assert!(proto > 0);
    assert_eq!(kernel.xcaf_get_referred_label(doc, proto).unwrap(), 0);
    let location = kernel.xcaf_get_label_location(doc, comp).unwrap();
    assert_eq!(location.len(), 12);
    assert!((location[3] - 10.0).abs() < 1e-9);
    assert!((location[11] - 5.0).abs() < 1e-9);
    kernel.xcaf_close(doc).unwrap();
}

#[test]
fn xcaf_add_reference_places_a_label_at_a_matrix() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let (doc, root, comp) = housing_with_gear(&mut kernel);
    let gear = kernel.xcaf_get_referred_label(doc, comp).unwrap();
    // A quarter turn about Y, then a shift along X.
    let quarter_turn = [0.0, 0.0, 1.0, 40.0, 0.0, 1.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0];
    let place = |kernel: &mut OcctKernel, m: [f64; 12]| {
        kernel.xcaf_add_reference(
            doc, root, gear, m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7], m[8], m[9], m[10],
            m[11],
        )
    };

    let placed = place(&mut kernel, quarter_turn).unwrap();
    assert_eq!(kernel.xcaf_get_referred_label(doc, placed).unwrap(), gear);
    let location = kernel.xcaf_get_label_location(doc, placed).unwrap();
    for (got, want) in location.iter().zip(quarter_turn) {
        assert!((got - want).abs() < 1e-9, "{location:?}");
    }

    let mut mirrored = quarter_turn;
    mirrored[5] = -1.0;
    assert!(place(&mut kernel, mirrored).is_err());
    kernel.xcaf_close(doc).unwrap();
}

#[test]
fn xcaf_add_component_places_a_one_solid_compound_as_a_part() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let (doc, root, _) = housing_with_gear(&mut kernel);
    let solid = kernel.make_box(2.0, 2.0, 2.0).unwrap();
    let wrapper = kernel.make_compound(&[solid]).unwrap();

    let placed = kernel
        .xcaf_add_component(doc, root, wrapper, 30.0, 0.0, 0.0, 0.0, 0.0, 0.0)
        .unwrap();
    let part = kernel.xcaf_get_referred_label(doc, placed).unwrap();
    assert!(!kernel.xcaf_get_label_info(doc, part).unwrap().is_assembly);
    assert_eq!(kernel.xcaf_get_referred_label(doc, part).unwrap(), 0);
    kernel.xcaf_close(doc).unwrap();
}

#[test]
fn xcaf_set_length_unit_sets_the_default_step_unit() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let (doc, _, _) = housing_with_gear(&mut kernel);
    assert!(kernel.xcaf_set_length_unit(doc, "furlong").is_err());
    kernel.xcaf_set_length_unit(doc, "inch").unwrap();
    let inches = kernel.xcaf_export_step(doc).unwrap();
    assert!(inches.contains("'INCH'"));
    let millimeters = kernel.xcaf_export_step_with_unit(doc, "mm").unwrap();
    assert!(!millimeters.contains("'INCH'"));
    kernel.xcaf_close(doc).unwrap();
}

#[test]
fn xcaf_export_glb() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let (doc, _, _) = housing_with_gear(&mut kernel);
    let glb = kernel.xcaf_export_glb(doc, 0.5, 0.5).unwrap();
    assert_eq!(&glb[..4], b"glTF");
    assert_eq!(u32::from_le_bytes(glb[4..8].try_into().unwrap()), 2);
    let length = u32::from_le_bytes(glb[8..12].try_into().unwrap()) as usize;
    assert_eq!(length, glb.len());
    kernel.xcaf_close(doc).unwrap();
}

#[test]
fn xcaf_export_glb_with_options() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let (doc, _, _) = housing_with_gear(&mut kernel);
    kernel.xcaf_set_length_unit(doc, "mm").unwrap();
    let contains = |glb: &[u8], text: &[u8]| glb.windows(text.len()).any(|w| w == text);
    let plain = kernel.xcaf_export_glb(doc, 0.5, 0.5).unwrap();
    assert!(contains(&plain, b"gear-1"));
    assert!(!contains(&plain, b"TEXCOORD_0"));

    let mut export = |unit: &str, node: &str, mesh: &str, uvs: bool| {
        kernel.xcaf_export_glb_with_options(doc, 0.5, 0.5, unit, node, mesh, uvs)
    };
    assert_eq!(export("", "", "", false).unwrap(), plain);

    // The document is in millimeters, so the default GLB is in meters.
    assert_ne!(export("mm", "", "", false).unwrap(), plain);

    let unnamed = export("", "empty", "empty", false).unwrap();
    assert!(!contains(&unnamed, b"gear-1"));

    let uvs = export("", "", "", true).unwrap();
    assert!(contains(&uvs, b"TEXCOORD_0"));

    for (unit, node, mesh) in [("furlong", "", ""), ("", "bogus", ""), ("", "", "bogus")] {
        assert!(
            export(unit, node, mesh, false).is_err(),
            "accepted unit {unit:?}, node {node:?}, mesh {mesh:?}"
        );
    }
    kernel.xcaf_close(doc).unwrap();
}

#[test]
fn xcaf_step_roundtrip() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let (doc, _, _) = housing_with_gear(&mut kernel);
    let step = kernel.xcaf_export_step(doc).unwrap();
    assert!(step.contains("STEP"));
    kernel.xcaf_close(doc).unwrap();

    let imported = kernel.xcaf_import_step(&step).unwrap();
    let roots = kernel.xcaf_get_root_labels(imported).unwrap();
    assert_eq!(roots.len(), 1);
    let root_info = kernel.xcaf_get_label_info(imported, roots[0]).unwrap();
    assert_eq!(root_info.name, "housing");
    assert!(root_info.shape_id > 0);
    kernel.xcaf_close(imported).unwrap();
}

#[test]
fn enumerated_sub_shapes_feed_back_into_modelling() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    // get_sub_shapes hands back the same handle type the modelling calls take,
    // so an enumerated edge can be filleted without leaving the type system.
    let box_id = kernel.make_box(10.0, 10.0, 10.0).unwrap();
    let edges = kernel.get_sub_shapes(box_id, "edge").unwrap();
    assert_eq!(edges.len(), 12);

    let rounded = kernel.fillet(box_id, &edges[..1], 1.0).unwrap();
    let volume = kernel.get_volume(rounded).unwrap();
    assert!(volume > 990.0 && volume < 1000.0, "volume {volume}");
}

#[test]
fn unbuildable_fillet_reports_an_error_instead_of_trapping() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    // A radius equal to the wall thickness drives OCCT's blend solver into an
    // adaptor holding no curve. Through wasmtime that dereference used to be a
    // trap, which no caller can handle (#348).
    let solid = kernel.make_box(40.0, 30.0, 20.0).unwrap();
    let top = kernel
        .get_sub_shapes(solid, "face")
        .unwrap()
        .into_iter()
        .find(|f| kernel.get_bounding_box(*f, false).unwrap().min.z > 19.999)
        .expect("top face");
    let shelled = kernel.shell(solid, &[top], 2.0, 1e-3).unwrap();

    let edges = kernel.get_sub_shapes(shelled, "edge").unwrap();
    let rim = edges
        .iter()
        .copied()
        .find(|e| {
            let b = kernel.get_bounding_box(*e, false).unwrap();
            b.min.z > 19.999 && b.min.x < 0.001 && b.max.x < 0.001
        })
        .expect("rim edge");

    let failure = kernel.fillet(shelled, &[rim], 2.0).unwrap_err();
    assert!(
        format!("{failure}").contains("fillet"),
        "expected a fillet error, got: {failure}"
    );

    // The store survives the failure, so the next build still works.
    let corner = edges
        .iter()
        .copied()
        .find(|e| {
            let b = kernel.get_bounding_box(*e, false).unwrap();
            b.min.x > 39.999 && b.min.y > 29.999
        })
        .expect("corner edge");
    let good = kernel.fillet(shelled, &[corner], 1.0).unwrap();
    let volume = kernel.get_volume(good).unwrap();
    assert!((7140.0..7152.0).contains(&volume), "volume {volume}");
}

/// L-shaped prism, 20 x 20 x 10, with one concave vertical edge at (10, 10).
/// Offsetting inward pulls that edge's two faces apart, so the join type
/// decides whether the gap is bridged by a cylinder (Arc) or planes (Intersection).
fn l_prism(kernel: &mut OcctKernel) -> ShapeHandle {
    let a = kernel.make_box(20.0, 10.0, 10.0).unwrap();
    let b = kernel.make_box(10.0, 20.0, 10.0).unwrap();
    let fused = kernel.fuse(a, b).unwrap();
    kernel.unify_same_domain(fused).unwrap()
}

fn all_planar(kernel: &mut OcctKernel, shape: ShapeHandle) -> bool {
    kernel
        .get_sub_shapes(shape, "face")
        .unwrap()
        .into_iter()
        .all(|f| kernel.surface_type(f).unwrap() == "plane")
}

fn top_face(kernel: &mut OcctKernel, shape: ShapeHandle) -> ShapeHandle {
    kernel
        .get_sub_shapes(shape, "face")
        .unwrap()
        .into_iter()
        .find(|f| kernel.get_bounding_box(*f, false).unwrap().min.z > 9.999)
        .expect("top face")
}

// Raw join codes: 0 = Arc, 1 = Intersection, 2 = Tangent (rejected in 3D).
const ARC: i32 = 0;
const INTERSECTION: i32 = 1;
const TANGENT: i32 = 2;
const BOUND: i32 = 1_000_000;

#[test]
fn join_type_keeps_the_concave_edge_sharp() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    // Intersection keeps a 2 x 2 square at the concave edge where Arc keeps a
    // quarter circle of radius 2.
    let corner = 4.0 - std::f64::consts::PI;

    let solid = l_prism(&mut kernel);
    let arc = kernel.offset_with_join(solid, -2.0, 1e-6, ARC).unwrap();
    let sharp = kernel
        .offset_with_join(solid, -2.0, 1e-6, INTERSECTION)
        .unwrap();
    assert!(!all_planar(&mut kernel, arc));
    assert!(all_planar(&mut kernel, sharp));
    let lost = kernel.get_volume(arc).unwrap() - kernel.get_volume(sharp).unwrap();
    assert!(
        (lost - corner * 6.0).abs() < 1e-2,
        "offset volume difference {lost}"
    );

    let top = top_face(&mut kernel, solid);
    let arc = kernel
        .shell_with_join(solid, &[top], 2.0, 1e-6, ARC)
        .unwrap();
    let sharp = kernel
        .shell_with_join(solid, &[top], 2.0, 1e-6, INTERSECTION)
        .unwrap();
    assert!(kernel.is_valid(sharp).unwrap());
    assert!(all_planar(&mut kernel, sharp));
    let extra = kernel.get_volume(sharp).unwrap() - kernel.get_volume(arc).unwrap();
    assert!(
        (extra - corner * 8.0).abs() < 1e-2,
        "shell volume difference {extra}"
    );
}

#[test]
fn history_join_variants_return_a_usable_result() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let solid = l_prism(&mut kernel);
    let hashes: Vec<i32> = kernel
        .get_sub_shapes(solid, "face")
        .unwrap()
        .into_iter()
        .map(|f| kernel.hash_code(f, BOUND).unwrap())
        .collect();

    let evo = kernel
        .offset_with_history_and_join(solid, -2.0, 1e-6, &hashes, BOUND, INTERSECTION)
        .unwrap();
    assert!(all_planar(&mut kernel, evo.result()));
    assert!(!evo.generated.is_empty());

    let top = top_face(&mut kernel, solid);
    let evo = kernel
        .shell_with_history_and_join(solid, &[top], 2.0, 1e-6, &hashes, BOUND, INTERSECTION)
        .unwrap();
    assert!(all_planar(&mut kernel, evo.result()));
    assert!(!evo.modified.is_empty());
    let plain = kernel
        .shell_with_join(solid, &[top], 2.0, 1e-6, INTERSECTION)
        .unwrap();
    let with_history = kernel.get_volume(evo.result()).unwrap();
    assert!((with_history - kernel.get_volume(plain).unwrap()).abs() < 1e-6);
}

#[test]
fn join_type_rejects_tangent() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let solid = l_prism(&mut kernel);
    let err = kernel
        .offset_with_join(solid, -2.0, 1e-6, TANGENT)
        .unwrap_err();
    assert!(format!("{err}").contains("joinType"), "got: {err}");
    let err = kernel
        .offset_with_history_and_join(solid, -2.0, 1e-6, &[], 1, TANGENT)
        .unwrap_err();
    assert!(format!("{err}").contains("joinType"), "got: {err}");

    // The store survives the rejection.
    assert!(kernel.offset_with_join(solid, -2.0, 1e-6, ARC).is_ok());
}

/// The four edges of a 10 mm cube that run along Z.
fn vertical_edges(kernel: &mut OcctKernel, solid: ShapeHandle) -> Vec<ShapeHandle> {
    let edges = kernel.get_sub_shapes(solid, "edge").unwrap();
    edges
        .into_iter()
        .filter(|&edge| {
            let bb = kernel.get_bounding_box(edge, false).unwrap();
            (bb.max.z - bb.min.z) > 1.0
        })
        .collect()
}

#[test]
fn fillet_radii_gives_each_edge_its_own_radius() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let cube = kernel.make_box(10.0, 10.0, 10.0).unwrap();
    let edges = vertical_edges(&mut kernel, cube);
    assert_eq!(edges.len(), 4);
    let loss = |r: f64| (1.0 - std::f64::consts::FRAC_PI_4) * r * r * 10.0;

    let rounded = kernel
        .fillet_radii(cube, &edges, &[1.0, 1.0, 3.0, 3.0], &[1.0, 1.0, 3.0, 3.0])
        .unwrap();
    let volume = kernel.get_volume(rounded).unwrap();
    let removed: f64 = [1.0, 1.0, 3.0, 3.0].into_iter().map(loss).sum();
    let expected = 1000.0 - removed;
    assert!(
        (volume - expected).abs() < 1e-6,
        "volume {volume}, expected {expected}"
    );

    let history = kernel
        .fillet_radii_with_history(cube, &edges, &[1.0; 4], &[3.0; 4], &[], 1 << 20)
        .unwrap();
    let radius_one: f64 = [1.0; 4].into_iter().map(loss).sum();
    assert!(kernel.get_volume(history.result()).unwrap() < 1000.0 - radius_one);
}

#[test]
fn fillet_concave_scoops_a_quarter_round_along_an_edge() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let cube = kernel.make_box(10.0, 10.0, 10.0).unwrap();
    let edges = vertical_edges(&mut kernel, cube);

    let scooped = kernel.fillet_concave(cube, &edges[..1], 2.0).unwrap();

    let volume = kernel.get_volume(scooped).unwrap();
    let removed = std::f64::consts::FRAC_PI_4 * 2.0 * 2.0 * 10.0;
    let expected = 1000.0 - removed;
    assert!(
        (volume - expected).abs() < 1e-6,
        "volume {volume}, expected {expected}"
    );
    assert!(kernel.fillet_concave(cube, &edges[..1], 0.0).is_err());
}

#[test]
fn chamfer_distances_and_angles_per_edge() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let cube = kernel.make_box(10.0, 10.0, 10.0).unwrap();
    let edges = vertical_edges(&mut kernel, cube);

    let symmetric = kernel
        .chamfer_distances(
            cube,
            &edges,
            &[1.0, 1.0, 2.0, 2.0],
            &[1.0, 1.0, 2.0, 2.0],
            &[],
        )
        .unwrap();
    assert!((kernel.get_volume(symmetric).unwrap() - 950.0).abs() < 1e-6);

    let asymmetric = kernel
        .chamfer_distances(cube, &edges, &[1.0; 4], &[3.0; 4], &[])
        .unwrap();
    assert!((kernel.get_volume(asymmetric).unwrap() - 940.0).abs() < 1e-6);

    let angled = kernel
        .chamfer_dist_angles(cube, &edges, &[1.0; 4], &[45.0; 4], &[])
        .unwrap();
    assert!((kernel.get_volume(angled).unwrap() - 980.0).abs() < 1e-6);

    let hashes: Vec<i32> = kernel
        .get_sub_shapes(cube, "face")
        .unwrap()
        .into_iter()
        .map(|f| kernel.hash_code(f, BOUND).unwrap())
        .collect();
    let angled_history = kernel
        .chamfer_dist_angles_with_history(cube, &edges, &[1.0; 4], &[45.0; 4], &[], &hashes, BOUND)
        .unwrap();
    assert!((kernel.get_volume(angled_history.result()).unwrap() - 980.0).abs() < 1e-6);
    assert!(!angled_history.modified.is_empty());

    let err = kernel
        .chamfer_distances(cube, &edges, &[1.0; 4], &[1.0; 3], &[])
        .unwrap_err();
    assert!(err.to_string().contains("one entry per edge"), "{err}");
}

#[test]
fn draft_faces_pivot_about_the_neutral_plane() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let cube = kernel
        .make_box_from_corners(0.0, 0.0, 100.0, 10.0, 10.0, 110.0)
        .unwrap();
    let faces = kernel.get_sub_shapes(cube, "face").unwrap();
    let mut sides = Vec::new();
    for face in faces {
        let center = kernel.get_surface_center_of_mass(face).unwrap();
        if (center[2] - 105.0).abs() < 1e-9 {
            sides.push(face);
        }
    }
    assert_eq!(sides.len(), 4);
    let angle = 5f64.to_radians();
    let drafted = kernel
        .draft_faces(
            cube,
            &sides[..1],
            &[angle],
            0.0,
            0.0,
            1.0,
            0.0,
            0.0,
            100.0,
            0.0,
            0.0,
            1.0,
        )
        .unwrap();
    let wedge = 500.0 * angle.tan();
    let expected = 1000.0 - wedge;
    let volume = kernel.get_volume(drafted).unwrap();
    assert!(
        (volume - expected).abs() < 1e-6,
        "volume {volume}, expected {expected}"
    );

    let all = kernel
        .draft_faces(
            cube,
            &sides,
            &[angle; 4],
            0.0,
            0.0,
            1.0,
            0.0,
            0.0,
            100.0,
            0.0,
            0.0,
            1.0,
        )
        .unwrap();
    assert!(kernel.get_volume(all).unwrap() < volume);
}

#[test]
fn step_export_writes_the_requested_unit() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let cube = kernel.make_box(25.4, 25.4, 25.4).unwrap();
    let step = kernel.export_step_with_unit(cube, "inch").unwrap();
    assert!(step.contains("CONVERSION_BASED_UNIT('INCH'"));
    let back = kernel.import_step(&step).unwrap();
    let volume = kernel.get_volume(back).unwrap();
    assert!((volume - 25.4f64.powi(3)).abs() < 1e-6, "volume {volume}");
    assert!(kernel.export_step_with_unit(cube, "furlong").is_err());

    let doc = kernel.xcaf_new_document().unwrap();
    let label = kernel.xcaf_add_shape(doc, cube).unwrap();
    kernel.xcaf_set_name(doc, label, "Größe").unwrap();
    kernel
        .xcaf_set_color(doc, label, 128.0 / 255.0, 0.5, 0.5)
        .unwrap();
    let info = kernel.xcaf_get_label_info(doc, label).unwrap();
    assert_eq!(info.name, "Größe");
    assert!((info.r - 128.0 / 255.0).abs() < 1e-6);
    let step = kernel.xcaf_export_step_with_unit(doc, "inch").unwrap();
    assert!(step.contains("CONVERSION_BASED_UNIT('INCH'"));
    assert!(
        step.contains("COLOUR_RGB('',0.50196"),
        "colour not written as sRGB"
    );
    kernel.xcaf_close(doc).unwrap();
}

/// The header's `FILE_SCHEMA` entry. OCCT wraps a long one across lines.
fn file_schema(step: &str) -> &str {
    let start = step.find("FILE_SCHEMA").unwrap();
    let len = step[start..].find(';').unwrap();
    &step[start..start + len]
}

#[test]
fn step_export_writes_the_requested_schema() {
    const AP214: &str = "'AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }'";
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    // The cone's lateral face is dropped unless DirectFaces runs, so it shows
    // that every protocol still writes it.
    let cone = kernel.make_cone(8.0, 0.0, 24.0).unwrap();
    for (schema, protocol) in [
        ("AP203", "'CONFIG_CONTROL_DESIGN'"),
        ("ap214", AP214),
        (
            "AP242",
            "'AP242_MANAGED_MODEL_BASED_3D_ENGINEERING_MIM_LF {1 0 10303 442 1 1 4 }'",
        ),
    ] {
        let step = kernel
            .export_step_with_options(cone, "inch", schema)
            .unwrap();
        assert!(file_schema(&step).contains(protocol), "{schema}: {step}");
        assert!(step.contains("CONVERSION_BASED_UNIT('INCH'"), "{schema}");
        assert_eq!(step.matches("CONICAL_SURFACE").count(), 1, "{schema}");

        let doc = kernel.xcaf_new_document().unwrap();
        kernel.xcaf_add_shape(doc, cone).unwrap();
        let step = kernel
            .xcaf_export_step_with_options(doc, "", schema)
            .unwrap();
        kernel.xcaf_close(doc).unwrap();
        assert!(
            file_schema(&step).contains(protocol),
            "xcaf {schema}: {step}"
        );
        assert!(step.contains(".MILLI."), "xcaf {schema}");
        assert_eq!(step.matches("CONICAL_SURFACE").count(), 1, "xcaf {schema}");
    }

    let step = kernel.export_step(cone).unwrap();
    assert_eq!(file_schema(&step), format!("FILE_SCHEMA(({AP214}))"));
    assert!(step.contains(".MILLI."));

    let err = kernel
        .export_step_with_options(cone, "", "AP209")
        .unwrap_err();
    assert!(
        format!("{err}").contains("unknown STEP schema 'AP209'"),
        "got: {err}"
    );
    let doc = kernel.xcaf_new_document().unwrap();
    assert!(
        kernel
            .xcaf_export_step_with_options(doc, "mm", "AP209")
            .is_err()
    );
    kernel.xcaf_close(doc).unwrap();
}

#[test]
fn freeform_bounds_and_volume_are_exact() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let ellipsoid = kernel.make_ellipsoid(3.0, 4.0, 5.0).unwrap();
    let bb = kernel.get_bounding_box(ellipsoid, false).unwrap();
    for (got, want) in [
        (bb.min.x, -3.0),
        (bb.min.y, -4.0),
        (bb.min.z, -5.0),
        (bb.max.x, 3.0),
        (bb.max.y, 4.0),
        (bb.max.z, 5.0),
    ] {
        assert!((got - want).abs() < 1e-6, "bound {got}, expected {want}");
    }
    let volume = kernel.get_volume(ellipsoid).unwrap();
    let expected = 4.0 / 3.0 * std::f64::consts::PI * 60.0;
    assert!(
        ((volume - expected) / expected).abs() < 1e-6,
        "volume {volume}"
    );
}

#[test]
fn fill_surface_passes_through_boundary_and_point() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let corners = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
    let edges: Vec<ShapeHandle> = (0..4)
        .map(|i| {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            kernel.make_line_edge(a.0, a.1, 0.0, b.0, b.1, 0.0).unwrap()
        })
        .collect();
    let face = kernel
        .fill_surface(&edges, &[], &[], &[], &[], &[5.0, 5.0, 2.0], 0, &[])
        .unwrap();
    assert_eq!(kernel.get_shape_type(face).unwrap(), "face");
    let apex = kernel.make_vertex(5.0, 5.0, 2.0).unwrap();
    let gap = kernel.distance_between(face, apex).unwrap();
    assert!(gap < 1e-3, "filling misses its point by {gap}");
    let bad = kernel.fill_surface(&edges, &[], &[], &[], &[], &[], 0, &[3.0]);
    assert!(bad.is_err(), "a short params vector must be rejected");
}

#[test]
fn edge_on_surface_follows_a_cylinder_across_its_seam() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let cylinder = kernel.make_cylinder(5.0, 10.0).unwrap();
    let face = kernel
        .get_sub_shapes(cylinder, "face")
        .unwrap()
        .into_iter()
        .find(|&f| kernel.surface_type(f).unwrap() == "cylinder")
        .unwrap();
    let points: Vec<f64> = (0..48)
        .flat_map(|i| {
            let t = std::f64::consts::TAU * f64::from(i) / 48.0;
            [5.0 * t.cos(), 5.0 * t.sin(), 5.0]
        })
        .collect();
    let edge = kernel.edge_on_surface(face, &points, 1e-4, true).unwrap();
    let length = kernel.get_length(edge).unwrap();
    let circumference = std::f64::consts::TAU * 5.0;
    assert!((length - circumference).abs() < 1e-2, "length {length}");
}

#[test]
fn fillet_with_history_reports_each_rounded_face_under_its_edge() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let cube = kernel.make_box(10.0, 10.0, 10.0).unwrap();
    let edges = vertical_edges(&mut kernel, cube);
    let evo = kernel
        .fillet_with_history(cube, &edges, 1.0, &[], BOUND)
        .unwrap();

    let mut round_faces = Vec::new();
    for face in kernel.get_sub_shapes(evo.result(), "face").unwrap() {
        if kernel.surface_type(face).unwrap() == "cylinder" {
            round_faces.push(kernel.hash_code(face, BOUND).unwrap());
        }
    }
    assert_eq!(round_faces.len(), 4);

    let mut generated = std::collections::HashMap::new();
    let mut rest = evo.edge_generated.as_slice();
    while let [input, count, tail @ ..] = rest {
        let (results, next) = tail.split_at(usize::try_from(*count).unwrap());
        generated.insert(*input, results.to_vec());
        rest = next;
    }
    let mut from_edges = Vec::new();
    for edge in edges {
        let hash = kernel.hash_code(edge, BOUND).unwrap();
        let faces: Vec<i32> = generated[&hash]
            .iter()
            .copied()
            .filter(|h| round_faces.contains(h))
            .collect();
        assert_eq!(faces.len(), 1, "edge {hash} generated {faces:?}");
        from_edges.extend(faces);
    }
    from_edges.sort_unstable();
    from_edges.dedup();
    assert_eq!(from_edges.len(), 4);
}

#[test]
fn nurbs_surface_is_the_surface_its_poles_describe() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    // A bilinear patch: degree 1 both ways, so its middle is the poles' mean.
    let poles = [
        0.0, 0.0, 0.0, 0.0, 10.0, 2.0, //
        10.0, 0.0, 4.0, 10.0, 10.0, 0.0,
    ];
    let face = kernel
        .nurbs_surface(
            &poles,
            &[],
            &[0.0, 1.0],
            &[0.0, 1.0],
            &[2, 2],
            &[2, 2],
            &[1, 1, 2, 2, 0, 0],
        )
        .unwrap();
    assert_eq!(kernel.surface_type(face).unwrap(), "bspline");
    let middle = kernel.make_vertex(5.0, 5.0, 1.5).unwrap();
    let gap = kernel.distance_between(face, middle).unwrap();
    assert!(gap < 1e-9, "the patch misses its middle by {gap}");
    let bad = kernel.nurbs_surface(
        &poles,
        &[],
        &[0.0, 1.0],
        &[0.0, 1.0],
        &[2, 1],
        &[2, 2],
        &[1, 1, 2, 2, 0, 0],
    );
    assert!(
        bad.is_err(),
        "multiplicities short of the poles must be rejected"
    );
}

fn assert_near(actual: Vec3, expected: [f64; 3]) {
    let delta = [
        actual.x - expected[0],
        actual.y - expected[1],
        actual.z - expected[2],
    ];
    assert!(
        delta.iter().all(|d| d.abs() < 1e-9),
        "{actual:?} is not {expected:?}"
    );
}

#[test]
fn curve_data_reads_exact_parameters() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let line = kernel
        .make_line_edge(1.0, 2.0, 3.0, 1.0, 2.0, 13.0)
        .unwrap();
    let data = kernel.curve_data(line).unwrap();
    assert!(data.first.abs() < 1e-9);
    assert!((data.last - 10.0).abs() < 1e-9);
    let CurveGeometry::Line { point, direction } = data.geometry else {
        panic!("expected a line, got {:?}", data.geometry);
    };
    assert_near(point, [1.0, 2.0, 3.0]);
    assert_near(direction, [0.0, 0.0, 1.0]);

    let circle = kernel
        .make_circle_edge(1.0, 2.0, 3.0, 0.0, 0.0, 1.0, 7.0)
        .unwrap();
    let CurveGeometry::Circle {
        center,
        axis,
        x_direction,
        radius,
    } = kernel.curve_data(circle).unwrap().geometry
    else {
        panic!("expected a circle");
    };
    assert_near(center, [1.0, 2.0, 3.0]);
    assert_near(axis, [0.0, 0.0, 1.0]);
    assert_near(x_direction, [1.0, 0.0, 0.0]);
    assert!((radius - 7.0).abs() < 1e-12);

    let bezier = kernel
        .make_bezier_edge(&[0.0, 0.0, 0.0, 1.0, 2.0, 0.0, 3.0, 0.0, 0.0])
        .unwrap();
    let CurveGeometry::Other { kind, bspline } = kernel.curve_data(bezier).unwrap().geometry else {
        panic!("expected another kind");
    };
    assert_eq!(kind, "bezier");
    assert_eq!(bspline.unwrap().degree, 2);

    let solid = kernel.make_box(1.0, 1.0, 1.0).unwrap();
    assert!(kernel.curve_data(solid).is_err());
}

#[test]
fn surface_data_reads_exact_parameters() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let cylinder = kernel.make_cylinder(5.0, 10.0).unwrap();
    let faces = kernel.get_sub_shapes(cylinder, "face").unwrap();
    let side = faces
        .into_iter()
        .find(|&f| kernel.surface_type(f).unwrap() == "cylinder")
        .unwrap();
    let SurfaceData::Cylinder { frame, radius } = kernel.surface_data(side).unwrap() else {
        panic!("expected a cylinder");
    };
    assert!((radius - 5.0).abs() < 1e-12);
    assert_near(frame.location, [0.0, 0.0, 0.0]);
    assert_near(frame.axis, [0.0, 0.0, 1.0]);
    assert!(frame.is_direct);

    let matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 2.0, 0.0, 0.0, 1.0, 3.0];
    let moved = kernel.located(side, &matrix).unwrap();
    let SurfaceData::Cylinder { frame, .. } = kernel.surface_data(moved).unwrap() else {
        panic!("expected a cylinder");
    };
    assert_near(frame.location, [1.0, 2.0, 3.0]);

    let poles = [
        0.0, 0.0, 0.0, 0.0, 10.0, 2.0, //
        10.0, 0.0, 4.0, 10.0, 10.0, 0.0,
    ];
    let face = kernel
        .nurbs_surface(
            &poles,
            &[],
            &[0.0, 1.0],
            &[0.0, 1.0],
            &[2, 2],
            &[2, 2],
            &[1, 1, 2, 2, 0, 0],
        )
        .unwrap();
    let SurfaceData::BSpline(data) = kernel.surface_data(face).unwrap() else {
        panic!("expected a B-spline");
    };
    assert_eq!((data.degree_u, data.degree_v), (1, 1));
    assert_eq!((data.nb_poles_u, data.nb_poles_v), (2, 2));
    assert_eq!(data.poles, poles);
    assert!(data.weights.is_empty());
    assert_eq!(data.knots_u, [0.0, 1.0]);
    assert_eq!(data.knots_v, [0.0, 1.0]);
    assert_eq!(data.multiplicities_u, [2, 2]);
    assert_eq!(data.multiplicities_v, [2, 2]);
    assert!(!data.periodic_u);
    assert!(!data.periodic_v);

    assert!(kernel.surface_data(cylinder).is_err());
}

/// Decode `[input, count, result...]` runs into `(input, results)` pairs.
fn runs(flat: &[i32]) -> Vec<(i32, Vec<i32>)> {
    let mut decoded = Vec::new();
    let mut rest = flat;
    while let [input, count, tail @ ..] = rest {
        let (results, next) = tail.split_at(usize::try_from(*count).unwrap());
        decoded.push((*input, results.to_vec()));
        rest = next;
    }
    decoded
}

#[test]
fn revolve_with_history_names_walls_and_caps() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let points = [
        [5.0, 0.0, 0.0],
        [8.0, 0.0, 0.0],
        [8.0, 0.0, 4.0],
        [5.0, 0.0, 4.0],
    ];
    let edges: Vec<_> = (0..4)
        .map(|i| {
            let (a, b) = (points[i], points[(i + 1) % 4]);
            kernel
                .make_line_edge(a[0], a[1], a[2], b[0], b[1], b[2])
                .unwrap()
        })
        .collect();
    let wire = kernel.make_wire(&edges).unwrap();
    let face = kernel.make_face(wire).unwrap();
    let evo = kernel
        .revolve_with_history(face, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.5, &[], BOUND)
        .unwrap();
    assert_eq!(evo.first_shape.len(), 1);
    assert_eq!(evo.last_shape.len(), 1);
    let walls = runs(&evo.edge_generated);
    assert_eq!(walls.len(), 4);

    let result_faces: Vec<i32> = kernel
        .get_sub_shapes(evo.result(), "face")
        .unwrap()
        .into_iter()
        .map(|f| kernel.hash_code(f, BOUND).unwrap())
        .collect();
    assert_eq!(result_faces.len(), 6);
    for hash in walls
        .iter()
        .flat_map(|(_, faces)| faces)
        .chain(&evo.first_shape)
        .chain(&evo.last_shape)
    {
        assert!(result_faces.contains(hash), "{hash} is not in the result");
    }

    let full = kernel
        .revolve_with_history(
            face,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            1.0,
            std::f64::consts::TAU,
            &[],
            BOUND,
        )
        .unwrap();
    assert!(full.first_shape.is_empty());
    assert!(full.last_shape.is_empty());
}

#[test]
fn sweep_and_pipe_with_history_pair_spine_and_profile_edges() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let spine_edges = [
        kernel
            .make_line_edge(0.0, 0.0, 0.0, 0.0, 0.0, 10.0)
            .unwrap(),
        kernel
            .make_line_edge(0.0, 0.0, 10.0, 0.0, 10.0, 10.0)
            .unwrap(),
    ];
    let spine = kernel.make_wire(&spine_edges).unwrap();
    let profile_edges = [
        kernel
            .make_line_edge(-1.0, 0.0, 0.0, 1.0, 0.0, 0.0)
            .unwrap(),
        kernel.make_line_edge(1.0, 0.0, 0.0, 1.0, 1.0, 0.0).unwrap(),
    ];
    let profile = kernel.make_wire(&profile_edges).unwrap();

    let piped = kernel
        .pipe_with_history(profile, spine, &[], BOUND)
        .unwrap();
    let swept = kernel
        .sweep_with_history(profile, spine, 0, 0, &[], &[], BOUND)
        .unwrap();
    // Read back from the wires: make_wire can copy an edge to share a vertex.
    let spine_hashes: Vec<i32> = kernel
        .get_sub_shapes(spine, "edge")
        .unwrap()
        .into_iter()
        .map(|e| kernel.hash_code(e, BOUND).unwrap())
        .collect();
    let profile_hashes: Vec<i32> = kernel
        .get_sub_shapes(profile, "edge")
        .unwrap()
        .into_iter()
        .map(|e| kernel.hash_code(e, BOUND).unwrap())
        .collect();
    for evo in [piped, swept] {
        let walls = runs(&evo.edge_generated);
        assert_eq!(walls.len(), 2);
        assert!(evo.first_shape.is_empty());
        let result_faces: Vec<i32> = kernel
            .get_sub_shapes(evo.result(), "face")
            .unwrap()
            .into_iter()
            .map(|f| kernel.hash_code(f, BOUND).unwrap())
            .collect();

        let mut pairs = Vec::new();
        let mut rest = evo.spine_generated.as_slice();
        while let [spine_hash, profile_hash, count, tail @ ..] = rest {
            let (faces, next) = tail.split_at(usize::try_from(*count).unwrap());
            assert!(!faces.is_empty());
            let (_, wall) = walls.iter().find(|(edge, _)| edge == profile_hash).unwrap();
            for face in faces {
                assert!(result_faces.contains(face), "{face} is not in the result");
                assert!(wall.contains(face), "{face} is not under its profile edge");
            }
            pairs.push((*spine_hash, *profile_hash));
            rest = next;
        }
        pairs.sort_unstable();
        let mut expected: Vec<(i32, i32)> = spine_hashes
            .iter()
            .flat_map(|s| profile_hashes.iter().map(|p| (*s, *p)))
            .collect();
        expected.sort_unstable();
        assert_eq!(pairs, expected);
    }

    let short = kernel.sweep_with_history(profile, spine, 0, 0, &[1.0], &[], BOUND);
    assert!(short.is_err(), "a short options list must be rejected");
    let mut options = [0.0; 17];
    options[3] = 1.0;
    options[16] = 1.0;
    for bad in [f64::NAN, f64::INFINITY, 0.5, 3e10] {
        options[0] = bad;
        let swept = kernel.sweep_with_history(profile, spine, 0, 0, &options, &[], BOUND);
        assert!(swept.is_err(), "a mode of {bad} must be rejected");
    }
}

#[test]
fn loft_and_unify_with_history_report_their_inputs() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let bottom = kernel
        .make_circle_edge(0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 5.0)
        .unwrap();
    let top = kernel
        .make_circle_edge(0.0, 0.0, 10.0, 0.0, 0.0, 1.0, 3.0)
        .unwrap();
    let wires = [
        kernel.make_wire(&[bottom]).unwrap(),
        kernel.make_wire(&[top]).unwrap(),
    ];
    let evo = kernel
        .loft_with_history(&wires, true, false, 0, 0, &[], BOUND)
        .unwrap();
    assert_eq!(evo.first_shape.len(), 1);
    assert_eq!(evo.last_shape.len(), 1);
    assert_eq!(runs(&evo.edge_generated).len(), 2);

    let left = kernel.make_box(10.0, 10.0, 10.0).unwrap();
    let right = kernel.make_box(10.0, 10.0, 10.0).unwrap();
    let right = kernel.translate(right, 10.0, 0.0, 0.0).unwrap();
    let fused = kernel.fuse(left, right).unwrap();
    let hashes: Vec<i32> = kernel
        .get_sub_shapes(fused, "face")
        .unwrap()
        .into_iter()
        .map(|f| kernel.hash_code(f, BOUND).unwrap())
        .collect();
    let unified = kernel
        .unify_same_domain_with_history(fused, &hashes, BOUND)
        .unwrap();
    assert_eq!(
        kernel
            .get_sub_shapes(unified.result(), "face")
            .unwrap()
            .len(),
        6
    );
    assert!(!unified.modified.is_empty());

    let matrix = [1.0, 0.0, 0.0, 5.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];
    let moved = kernel
        .transform_with_history(left, &matrix, &[], BOUND)
        .unwrap();
    assert!(moved.first_shape.is_empty());
    assert!(!moved.edge_modified.is_empty());
}

#[test]
fn thread_groove_is_a_valid_solid_of_the_exact_volume() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    // An ISO 68-1 M6 x 1 shaft groove, 10 long: the trapezoid in the meridian
    // plane swept round the axis as many turns as the length holds (Pappus).
    let (pitch, length) = (1.0_f64, 10.0_f64);
    let h = 3.0_f64.sqrt() / 2.0 * pitch;
    let (cover, root) = (3.0, (-5.0 / 8.0_f64).mul_add(h, 3.0));
    let (cover_half, root_half) = (7.0 * pitch / 16.0, pitch / 8.0);
    let r = [cover, root, root, cover];
    let z = [-cover_half, -root_half, root_half, cover_half];
    let (mut area, mut moment) = (0.0, 0.0);
    for i in 0..4 {
        let j = (i + 1) % 4;
        let cross = r[i].mul_add(z[j], -(r[j] * z[i]));
        area += cross;
        moment = (r[i] + r[j]).mul_add(cross, moment);
    }
    let exact =
        (area / 2.0).abs() * std::f64::consts::TAU * (moment / (3.0 * area)) * (length / pitch);

    let groove = kernel
        .thread_groove(
            0.0, 0.0, 0.0, 0.0, 0.0, 1.0, pitch, length, cover, root, cover_half, root_half, 0.137,
        )
        .unwrap();
    assert!(kernel.is_valid(groove).unwrap());
    let volume = kernel.get_volume(groove).unwrap();
    assert!(
        (volume / exact - 1.0).abs() < 1e-4,
        "volume {volume}, exact {exact}"
    );

    // Within 1e-4 its helices take fewer spans, and the groove stays valid and
    // as exact; a non-positive tolerance builds the groove above, and one too
    // coarse for the groove's root is refused.
    let coarse = kernel
        .thread_groove_with_tolerance(
            0.0, 0.0, 0.0, 0.0, 0.0, 1.0, pitch, length, cover, root, cover_half, root_half, 0.137,
            1e-4,
        )
        .unwrap();
    assert!(kernel.is_valid(coarse).unwrap());
    let coarse_volume = kernel.get_volume(coarse).unwrap();
    assert!(
        (coarse_volume / exact - 1.0).abs() < 1e-4,
        "volume {coarse_volume}, exact {exact}"
    );
    let default = kernel
        .thread_groove_with_tolerance(
            0.0, 0.0, 0.0, 0.0, 0.0, 1.0, pitch, length, cover, root, cover_half, root_half, 0.137,
            0.0,
        )
        .unwrap();
    assert!((kernel.get_volume(default).unwrap() - volume).abs() < f64::EPSILON * volume);
    assert!(
        kernel
            .thread_groove_with_tolerance(
                0.0, 0.0, 0.0, 0.0, 0.0, 1.0, pitch, length, cover, root, cover_half, root_half,
                0.137, 1e-2,
            )
            .is_err()
    );
}

#[test]
fn cast_rays_finds_the_nearest_face_of_each_ray() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let block = kernel.make_box(10.0, 20.0, 30.0).unwrap();
    let cylinder = kernel.make_cylinder(2.0, 30.0).unwrap();
    let bore = kernel.translate(cylinder, 5.0, 10.0, 0.0).unwrap();
    let plate = kernel.cut(block, bore).unwrap();
    // from the bore's axis to its wall, from outside to the face at x = 0, and
    // along the bore, which crosses nothing
    let rays = [
        5.0, 10.0, 15.0, 10.0, 0.0, 0.0, //
        -5.0, 5.0, 5.0, 10.0, 0.0, 0.0, //
        5.0, 10.0, 15.0, 0.0, 0.0, 10.0,
    ];
    let hits = kernel.cast_rays(plate, &rays, 1e-7).unwrap();
    assert_eq!(hits.len(), 15);
    assert!((hits[0] - 2.0).abs() < 1e-6, "bore wall at {}", hits[0]);
    assert!((hits[1] - 7.0).abs() < 1e-6, "bore wall at x = {}", hits[1]);
    let faces = kernel.get_sub_shapes(plate, "face").unwrap();
    // the face's position comes back as a double, which f64::from(u32) meets
    // exactly
    let position = (0_u32..)
        .take(faces.len())
        .position(|i| (f64::from(i) - hits[4]).abs() < 0.5)
        .unwrap();
    let bore_face = faces[position];
    assert_eq!(kernel.surface_type(bore_face).unwrap(), "cylinder");
    assert!((hits[5] - 5.0).abs() < 1e-6, "face at {}", hits[5]);
    assert!(
        hits[10] < 0.0,
        "the ray along the bore met a face at {}",
        hits[10]
    );
    assert!(
        hits[14] < 0.0,
        "the ray along the bore met face {}",
        hits[14]
    );
    let bad = kernel.cast_rays(plate, &[1.0, 2.0], 1e-7);
    assert!(
        bad.is_err(),
        "a ray of fewer than six values must be rejected"
    );
}

#[test]
fn cast_rays_finds_the_face_that_a_ray_starts_on() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let block = kernel.make_box(10.0, 20.0, 30.0).unwrap();
    let faces = kernel.get_sub_shapes(block, "face").unwrap();
    // an origin on each face and a direction into the box; the axis names the
    // coordinate that the face holds constant
    let starts: [([f64; 6], usize); 6] = [
        ([0.0, 10.0, 15.0, 4.0, 0.0, 0.0], 0),
        ([10.0, 10.0, 15.0, -4.0, 0.0, 0.0], 0),
        ([5.0, 0.0, 15.0, 0.0, 4.0, 0.0], 1),
        ([5.0, 20.0, 15.0, 0.0, -4.0, 0.0], 1),
        ([5.0, 10.0, 0.0, 0.0, 0.0, 4.0], 2),
        ([5.0, 10.0, 30.0, 0.0, 0.0, -4.0], 2),
    ];
    for (ray, axis) in starts {
        // one call for each ray, so that it is the first ray of its intersector
        let hit = kernel.cast_rays(block, &ray, 1e-7).unwrap();
        assert!(hit[4] >= 0.0, "the ray from {:?} met no face", &ray[..3]);
        assert!(
            hit[0].abs() < 1e-9,
            "the ray from {:?} met a face at {}",
            &ray[..3],
            hit[0]
        );
        let position = (0_u32..)
            .take(faces.len())
            .position(|i| (f64::from(i) - hit[4]).abs() < 0.5)
            .unwrap();
        let bounds = kernel.get_bounding_box(faces[position], false).unwrap();
        let (low, high) = match axis {
            0 => (bounds.min.x, bounds.max.x),
            1 => (bounds.min.y, bounds.max.y),
            _ => (bounds.min.z, bounds.max.z),
        };
        assert!(
            (low - ray[axis]).abs() < 1e-6 && (high - ray[axis]).abs() < 1e-6,
            "the ray from {:?} met the face from {low} to {high}",
            &ray[..3]
        );
    }
}

#[test]
fn offset_faces_moves_selected_faces_only() {
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let block = kernel.make_box(20.0, 30.0, 10.0).unwrap();
    let mut top = None;
    for face in kernel.get_sub_shapes(block, "face").unwrap() {
        let center = kernel.get_surface_center_of_mass(face).unwrap();
        if (center[2] - 10.0).abs() < 1e-9 {
            top = Some(face);
        }
    }
    let top = top.unwrap();

    let moved = kernel
        .offset_faces(block, &[top], &[-1.0], 0.0, 1e-6)
        .unwrap();
    assert!(kernel.is_valid(moved).unwrap());
    let volume = kernel.get_volume(moved).unwrap();
    assert!((volume - 5400.0).abs() < 1e-6, "volume {volume}");

    let grown = kernel
        .offset_faces(block, &[top], &[0.0], 1.0, 1e-6)
        .unwrap();
    let bounds = kernel.get_bounding_box(grown, false).unwrap();
    assert!((bounds.max.z - 10.0).abs() < 1e-6, "top {}", bounds.max.z);
    assert!((bounds.min.z + 1.0).abs() < 1e-6, "bottom {}", bounds.min.z);

    let hashes: Vec<i32> = kernel
        .get_sub_shapes(block, "face")
        .unwrap()
        .into_iter()
        .map(|f| kernel.hash_code(f, BOUND).unwrap())
        .collect();
    let evo = kernel
        .offset_faces_with_history(block, &[top], &[-1.0], 0.0, 1e-6, &hashes, BOUND)
        .unwrap();
    let volume = kernel.get_volume(evo.result()).unwrap();
    assert!((volume - 5400.0).abs() < 1e-6, "volume {volume}");
    assert_eq!(evo.generated.len(), 18);

    let err = kernel
        .offset_faces(block, &[top, top], &[-1.0, -2.0], 0.0, 1e-6)
        .unwrap_err();
    assert!(format!("{err}").contains("given twice"), "got: {err}");
    let err = kernel
        .offset_faces(block, &[top], &[], 0.0, 1e-6)
        .unwrap_err();
    assert!(
        format!("{err}").contains("one entry per face"),
        "got: {err}"
    );
}

#[test]
fn stretch_moves_the_part_past_a_plane() {
    // The 1440 mm³ block less 0.15 mm of its 18 x 4 section.
    const SHORTER: f64 = 1429.2;
    let Some(mut kernel) = try_kernel() else {
        return;
    };
    let block = kernel.make_box(20.0, 18.0, 4.0).unwrap();
    let mut wall = None;
    for face in kernel.get_sub_shapes(block, "face").unwrap() {
        let center = kernel.get_surface_center_of_mass(face).unwrap();
        if (center[0] - 20.0).abs() < 1e-9 {
            wall = Some(face);
        }
    }
    let wall = wall.unwrap();

    let shorter = kernel
        .stretch(block, 10.0, 0.0, 0.0, 1.0, 0.0, 0.0, -0.15)
        .unwrap();
    assert!(kernel.is_valid(shorter).unwrap());
    let volume = kernel.get_volume(shorter).unwrap();
    assert!((volume - SHORTER).abs() < 1e-6, "volume {volume}");

    let longer = kernel.stretch_face(block, wall, 1.0).unwrap();
    let bounds = kernel.get_bounding_box(longer, false).unwrap();
    assert!((bounds.max.x - 21.0).abs() < 1e-6, "end {}", bounds.max.x);

    let hashes: Vec<i32> = kernel
        .get_sub_shapes(block, "face")
        .unwrap()
        .into_iter()
        .map(|f| kernel.hash_code(f, BOUND).unwrap())
        .collect();
    let evo = kernel
        .stretch_face_with_history(block, wall, -0.15, &hashes, BOUND)
        .unwrap();
    let volume = kernel.get_volume(evo.result()).unwrap();
    assert!((volume - SHORTER).abs() < 1e-6, "volume {volume}");
    assert_eq!(evo.modified.len(), 18);
    let evo = kernel
        .stretch_with_history(block, 10.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.15, &hashes, BOUND)
        .unwrap();
    assert_eq!(evo.modified.len(), 18);

    let err = kernel
        .stretch(block, 10.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0)
        .unwrap_err();
    assert!(format!("{err}").contains("no length"), "got: {err}");
}
