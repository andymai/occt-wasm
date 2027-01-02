# Changelog

## [8.12.1](https://github.com/andymai/occt-wasm/compare/crate-v8.12.0...crate-v8.12.1) (2027-01-02)


### Bug Fixes

* **occt:** give equal corners equal patches when a fillet is wider than the corner radius ([#732](https://github.com/andymai/occt-wasm/issues/732)) ([7483aa9](https://github.com/andymai/occt-wasm/commit/7483aa9fbab272a24846f7386feabf39ed6a84ac))
* **occt:** keep the vertex where the rims of two holes touch ([#735](https://github.com/andymai/occt-wasm/issues/735)) ([4f8e404](https://github.com/andymai/occt-wasm/commit/4f8e404d7dfa3a80b348c8afc4c13a5f08370907))

## [8.12.0](https://github.com/andymai/occt-wasm/compare/crate-v8.11.1...crate-v8.12.0) (2027-01-01)


### Features

* **facade:** add curve-on-surface, wire order, tolerance and degenerate edge methods ([#726](https://github.com/andymai/occt-wasm/issues/726)) ([2d2a482](https://github.com/andymai/occt-wasm/commit/2d2a4823ae3236f7851f15b7bb4cad347edd5abb))

## [8.11.1](https://github.com/andymai/occt-wasm/compare/crate-v8.11.0...crate-v8.11.1) (2027-01-01)


### Bug Fixes

* **facade:** do not put a point outside of a freeform solid inside it ([#718](https://github.com/andymai/occt-wasm/issues/718)) ([7d5318a](https://github.com/andymai/occt-wasm/commit/7d5318a85637fab62dc1a3dfca929d1fdea28af2))
* **facade:** find the nearest points of two curved faces ([#717](https://github.com/andymai/occt-wasm/issues/717)) ([6f9eddd](https://github.com/andymai/occt-wasm/commit/6f9edddbe2648f73e59a46c1f09f8179d925bb13))

## [8.11.0](https://github.com/andymai/occt-wasm/compare/crate-v8.10.3...crate-v8.11.0) (2026-12-31)


### Features

* **facade:** add closestPoints to get the two nearest points of two shapes ([#716](https://github.com/andymai/occt-wasm/issues/716)) ([f6c2419](https://github.com/andymai/occt-wasm/commit/f6c24195fafbc03f68ea68e32c42c1aa68bd95e9))


### Bug Fixes

* **booleans:** give an error where OCCT misses a curve between curved faces ([#713](https://github.com/andymai/occt-wasm/issues/713)) ([6220c0f](https://github.com/andymai/occt-wasm/commit/6220c0f8d157b2b4272dc8870ebeb6f63d98dd95))
* **facade:** round edges that lie next to a flat edge ([#707](https://github.com/andymai/occt-wasm/issues/707)) ([140705b](https://github.com/andymai/occt-wasm/commit/140705b4428d0cd2a79662356161c637182c2aa2))


### Performance

* **booleans:** make booleans with a screw thread fast again ([#709](https://github.com/andymai/occt-wasm/issues/709)) ([ff73abb](https://github.com/andymai/occt-wasm/commit/ff73abb40e89e41571dbe1426d835d2b1311e76e))

## [8.10.3](https://github.com/andymai/occt-wasm/compare/crate-v8.10.2...crate-v8.10.3) (2026-12-30)


### Bug Fixes

* **booleans:** give the results of 5.31.0 and still leave the operands alone ([#698](https://github.com/andymai/occt-wasm/issues/698)) ([7c4b1d1](https://github.com/andymai/occt-wasm/commit/7c4b1d13252fee42c5fffbf5e25a9cc26eba4fdf))

## [8.10.2](https://github.com/andymai/occt-wasm/compare/crate-v8.10.1...crate-v8.10.2) (2026-12-30)


### Bug Fixes

* **booleans:** accept correct booleans that the check refused ([#694](https://github.com/andymai/occt-wasm/issues/694)) ([90680b5](https://github.com/andymai/occt-wasm/commit/90680b52b56e6a8874428cb265b613c60f9cbb02)), refs [#693](https://github.com/andymai/occt-wasm/issues/693)

## [8.10.1](https://github.com/andymai/occt-wasm/compare/crate-v8.10.0...crate-v8.10.1) (2026-12-30)


### Bug Fixes

* **booleans:** check a boolean where OCCT can lose faces ([#684](https://github.com/andymai/occt-wasm/issues/684)) ([5188b0d](https://github.com/andymai/occt-wasm/commit/5188b0dc20e16c3b106454d6839fe2a8cc4a03a1))
* **booleans:** close the intersection of shapes that touch while they cross ([#682](https://github.com/andymai/occt-wasm/issues/682)) ([7f9b9c1](https://github.com/andymai/occt-wasm/commit/7f9b9c11273b0bbf4390814f129ac980581ac820))
* **booleans:** forget the curve at a point where two faces touch ([#685](https://github.com/andymai/occt-wasm/issues/685)) ([bcc924a](https://github.com/andymai/occt-wasm/commit/bcc924ae199aa688d46abfaa60f272d4a0dd0040))
* **booleans:** leave the operands of a boolean as they were ([#676](https://github.com/andymai/occt-wasm/issues/676)) ([75c7cc7](https://github.com/andymai/occt-wasm/commit/75c7cc79894801f5b8c8dd1776a794cb10e1ad0e))
* **facade:** accept G2 support faces in fillSurface ([#677](https://github.com/andymai/occt-wasm/issues/677)) ([c4af4e0](https://github.com/andymai/occt-wasm/commit/c4af4e0594be9c9984a16cb4638a84b39b9a73a3))
* **facade:** keep approximatePoints near the line on long gaps ([#687](https://github.com/andymai/occt-wasm/issues/687)) ([f0790d2](https://github.com/andymai/occt-wasm/commit/f0790d28d2557886718c0aaadcaec943e83840ec))
* **facade:** keep the trimmed closed faces of a STEP file ([#681](https://github.com/andymai/occt-wasm/issues/681)) ([e50b1e8](https://github.com/andymai/occt-wasm/commit/e50b1e8738d9c4162d4fed36a0896593aa458a8e))
* **facade:** name a cone with a tip as a face draft cannot tilt ([#691](https://github.com/andymai/occt-wasm/issues/691)) ([b90503b](https://github.com/andymai/occt-wasm/commit/b90503b6eace360ac54b5530ba9af846fe0591cc))
* **facade:** refuse numbers that are not finite ([#683](https://github.com/andymai/occt-wasm/issues/683)) ([b248370](https://github.com/andymai/occt-wasm/commit/b24837050b356d6092a06d79f423eeabfc446493))
* **facade:** return the nearest point of an edge from projectPointOnEdge ([#690](https://github.com/andymai/occt-wasm/issues/690)) ([b5053f5](https://github.com/andymai/occt-wasm/commit/b5053f5853e378a53627c4b979a9d028473f570c))
* **facade:** round the corners of a solid that has flat edges ([#686](https://github.com/andymai/occt-wasm/issues/686)) ([caeb4a0](https://github.com/andymai/occt-wasm/commit/caeb4a06d02fd29023776a7f08fda6470244eefe))

## [8.10.0](https://github.com/andymai/occt-wasm/compare/crate-v8.9.0...crate-v8.10.0) (2026-12-28)


### Features

* **facade:** add a degree range, a tolerance and an x direction to three calls ([#660](https://github.com/andymai/occt-wasm/issues/660)) ([ec99638](https://github.com/andymai/occt-wasm/commit/ec996382ed512628b9f4c09dc54188282c3cc543))

## [8.9.0](https://github.com/andymai/occt-wasm/compare/crate-v8.8.0...crate-v8.9.0) (2026-12-28)


### Features

* **crate:** stop a call that passes an epoch deadline ([#650](https://github.com/andymai/occt-wasm/issues/650)) ([32d2541](https://github.com/andymai/occt-wasm/commit/32d25419e972123d0a4f82a21aa8d3acf37cad96))


### Bug Fixes

* **facade:** mesh a shape again when its stored mesh has a coarser angle ([#659](https://github.com/andymai/occt-wasm/issues/659)) ([4c43ad1](https://github.com/andymai/occt-wasm/commit/4c43ad139c7142bc9ec6cdb3871f336992af69a1))

## [8.8.0](https://github.com/andymai/occt-wasm/compare/crate-v8.7.0...crate-v8.8.0) (2026-12-26)


### Features

* **booleans:** add split options for BRepAlgoAPI_Splitter ([#648](https://github.com/andymai/occt-wasm/issues/648)) ([8c238f5](https://github.com/andymai/occt-wasm/commit/8c238f5abcecbcde9d8b40a8b534823312a4f9ad))
* **facade:** add threadGrooveWithTolerance to build a thread's groove within a tolerance ([#635](https://github.com/andymai/occt-wasm/issues/635)) ([25e6d44](https://github.com/andymai/occt-wasm/commit/25e6d44e8a5d5b876d4e83d0b50fa8f0fecbc552))
* **query:** add classifyPoint wrapping BRepClass3d_SolidClassifier ([#644](https://github.com/andymai/occt-wasm/issues/644)) ([41374de](https://github.com/andymai/occt-wasm/commit/41374dec0f9f9bbad7e3deb36929acf73d3e0e8a))


### Bug Fixes

* **crate:** require wasmtime 48.0.12 ([#637](https://github.com/andymai/occt-wasm/issues/637)) ([d5c250e](https://github.com/andymai/occt-wasm/commit/d5c250e9f3ae90b070baabd6a8ee0e5795bf589c))

## [8.7.0](https://github.com/andymai/occt-wasm/compare/crate-v8.6.1...crate-v8.7.0) (2026-12-15)


### Features

* **facade:** add conic curve construction and BSpline edit APIs ([#628](https://github.com/andymai/occt-wasm/issues/628)) ([57b3fdf](https://github.com/andymai/occt-wasm/commit/57b3fdf4260ac8c798b282136f615bf451b9331d))

## [8.6.1](https://github.com/andymai/occt-wasm/compare/crate-v8.6.0...crate-v8.6.1) (2026-12-14)


### Bug Fixes

* name Andy Aragon as the copyright holder in the license texts ([#625](https://github.com/andymai/occt-wasm/issues/625)) ([3b0d7e1](https://github.com/andymai/occt-wasm/commit/3b0d7e1a11650231450be2c5be31d7579c73fc6b))
* **occt:** keep a closed rim valid when a simplifying cut joins its arcs ([#624](https://github.com/andymai/occt-wasm/issues/624)) ([39c832b](https://github.com/andymai/occt-wasm/commit/39c832b964cea0905d35a6b4a304aa1125503e0c))
* **occt:** keep the result valid when a simplifying cut joins B-spline edges on a seam ([#609](https://github.com/andymai/occt-wasm/issues/609)) ([4ae2c89](https://github.com/andymai/occt-wasm/commit/4ae2c897dd13cb80716965090662df4e6986d4b4))
* **occt:** offset a filleted body whose offset faces have their own degenerated edges ([#626](https://github.com/andymai/occt-wasm/issues/626)) ([504c001](https://github.com/andymai/occt-wasm/commit/504c001cc436af4dc8122762cc98082a0b2caf2f))

## [8.6.0](https://github.com/andymai/occt-wasm/compare/crate-v8.5.0...crate-v8.6.0) (2026-12-08)


### Features

* **facade:** stretch a shape at a plane or behind a face ([#606](https://github.com/andymai/occt-wasm/issues/606)) ([b60a1ca](https://github.com/andymai/occt-wasm/commit/b60a1ca1faafd8e9421c94459296c11204a4fab0))

## [8.5.0](https://github.com/andymai/occt-wasm/compare/crate-v8.4.1...crate-v8.5.0) (2026-12-07)


### Features

* **facade:** offset selected faces of a solid (offsetFaces) ([#601](https://github.com/andymai/occt-wasm/issues/601)) ([56deb37](https://github.com/andymai/occt-wasm/commit/56deb3781319e1b10222a5731d878a481cd415fe))

## [8.4.1](https://github.com/andymai/occt-wasm/compare/crate-v8.4.0...crate-v8.4.1) (2026-12-06)


### Bug Fixes

* **crate:** require wasmtime 48.0.11 ([#597](https://github.com/andymai/occt-wasm/issues/597)) ([a91f8b5](https://github.com/andymai/occt-wasm/commit/a91f8b5f3feed131787d933aa00b14f2991cc387))
* **facade:** find the face that a ray starts on in castRays ([#593](https://github.com/andymai/occt-wasm/issues/593)) ([73ec669](https://github.com/andymai/occt-wasm/commit/73ec669ed491e3da3801ec717e86722cc603f761))

## [8.4.0](https://github.com/andymai/occt-wasm/compare/crate-v8.3.1...crate-v8.4.0) (2026-12-06)


### Features

* **facade:** add castRays to cast many rays with one face intersector ([#590](https://github.com/andymai/occt-wasm/issues/590)) ([cdddedb](https://github.com/andymai/occt-wasm/commit/cdddedb4f517dfac20c8c02576f59ac173e68786))

## [8.3.1](https://github.com/andymai/occt-wasm/compare/crate-v8.3.0...crate-v8.3.1) (2026-12-02)


### Bug Fixes

* **facade:** build outward shells at concave edges, explain shell errors ([#586](https://github.com/andymai/occt-wasm/issues/586)) ([e012946](https://github.com/andymai/occt-wasm/commit/e012946c390d2214047fc565cff1e6c62cbd67cf))
* **facade:** name the exception when OCCT fails with no text ([#583](https://github.com/andymai/occt-wasm/issues/583)) ([64e84b2](https://github.com/andymai/occt-wasm/commit/64e84b2ecac12d6dd65afcb5429b78bbd35256c2))

## [8.3.0](https://github.com/andymai/occt-wasm/compare/crate-v8.2.1...crate-v8.3.0) (2026-12-02)


### Features

* **facade:** configure glTF export unit, name formats and UV export ([#578](https://github.com/andymai/occt-wasm/issues/578)) ([20d08de](https://github.com/andymai/occt-wasm/commit/20d08de0249659672ec209c30fbc50b6ecfa6d40)), closes [#579](https://github.com/andymai/occt-wasm/issues/579)

## [8.2.1](https://github.com/andymai/occt-wasm/compare/crate-v8.2.0...crate-v8.2.1) (2026-12-02)


### Bug Fixes

* **facade:** refuse an inward shell, offset or thicken that leaves no solid ([#574](https://github.com/andymai/occt-wasm/issues/574)) ([b4284be](https://github.com/andymai/occt-wasm/commit/b4284becd523f365d903b3fa3a367a2d848dbc1b))
* ship the RapidJSON license text in both packages ([#573](https://github.com/andymai/occt-wasm/issues/573)) ([6dec836](https://github.com/andymai/occt-wasm/commit/6dec836eb65639738f3b057c2501685c3ce936b2))

## [8.2.0](https://github.com/andymai/occt-wasm/compare/crate-v8.1.4...crate-v8.2.0) (2026-12-01)


### Features

* **facade:** add filletConcave to scoop a round channel along edges ([#568](https://github.com/andymai/occt-wasm/issues/568)) ([a669787](https://github.com/andymai/occt-wasm/commit/a6697877982eb0b9a04ff24e5c6b8d004f7c73f6))

## [8.1.4](https://github.com/andymai/occt-wasm/compare/crate-v8.1.3...crate-v8.1.4) (2026-12-01)


### Bug Fixes

* **facade:** fillet correctly after generalTransform ([#564](https://github.com/andymai/occt-wasm/issues/564)) ([703699a](https://github.com/andymai/occt-wasm/commit/703699a84568b44bfb65621c4abf0619b181a586)), closes [#552](https://github.com/andymai/occt-wasm/issues/552)

## [8.1.3](https://github.com/andymai/occt-wasm/compare/crate-v8.1.2...crate-v8.1.3) (2026-12-01)


### Bug Fixes

* **facade:** refuse empty offsets and return thick solids the right way out ([#560](https://github.com/andymai/occt-wasm/issues/560)) ([20aed60](https://github.com/andymai/occt-wasm/commit/20aed605e6503a422e63366d422d761dc7c7d63d)), closes [#553](https://github.com/andymai/occt-wasm/issues/553)

## [8.1.2](https://github.com/andymai/occt-wasm/compare/crate-v8.1.1...crate-v8.1.2) (2026-12-01)


### Bug Fixes

* **facade:** refuse broken fillet and chamfer results ([#557](https://github.com/andymai/occt-wasm/issues/557)) ([007a6ca](https://github.com/andymai/occt-wasm/commit/007a6ca972743622ff7af3a2056550a9c0df0cce)), closes [#551](https://github.com/andymai/occt-wasm/issues/551)

## [8.1.1](https://github.com/andymai/occt-wasm/compare/crate-v8.1.0...crate-v8.1.1) (2026-12-01)


### Bug Fixes

* **facade:** place a compound around one shape as that shape in addChild ([#554](https://github.com/andymai/occt-wasm/issues/554)) ([4ed8adc](https://github.com/andymai/occt-wasm/commit/4ed8adcdc010e94ac444510271c25302840d6e75))

## [8.1.0](https://github.com/andymai/occt-wasm/compare/crate-v8.0.0...crate-v8.1.0) (2026-12-01)


### Features

* **facade:** add XCAFDocument.addReference to place a label at a 3x4 matrix ([#548](https://github.com/andymai/occt-wasm/issues/548)) ([a679d78](https://github.com/andymai/occt-wasm/commit/a679d785b0c7533edfad4035c7db705633d5b8c0))
* **facade:** add XCAFDocument.setLengthUnit to declare a document's unit ([#549](https://github.com/andymai/occt-wasm/issues/549)) ([51082d0](https://github.com/andymai/occt-wasm/commit/51082d035b8e08df0782ba5bcf58a36420b567a9)), closes [#541](https://github.com/andymai/occt-wasm/issues/541)


### Bug Fixes

* **facade:** keep a sub-assembly current when a located shape placed it ([798a857](https://github.com/andymai/occt-wasm/commit/798a8570a077dbc1a39606d7770b5159e5fa7103))
* **facade:** place a repeated sub-assembly handle as that sub-assembly ([798a857](https://github.com/andymai/occt-wasm/commit/798a8570a077dbc1a39606d7770b5159e5fa7103))
* **facade:** refuse a child that would put an XCAF assembly inside itself ([#546](https://github.com/andymai/occt-wasm/issues/546)) ([3c23281](https://github.com/andymai/occt-wasm/commit/3c232815f0b2bf513223a698cc7607052bc7bccc))
* **facade:** refuse sweep and fill inputs that crashed the kernel ([#550](https://github.com/andymai/occt-wasm/issues/550)) ([92f58b5](https://github.com/andymai/occt-wasm/commit/92f58b5ebf6cdd59605fd3de4fd258b5669a6479))
* ship the license texts and the source location in both packages ([#543](https://github.com/andymai/occt-wasm/issues/543)) ([d54979d](https://github.com/andymai/occt-wasm/commit/d54979dc67b523a0cf4f341223c99d9b7bd51d05)), closes [#542](https://github.com/andymai/occt-wasm/issues/542)


### Performance

* **facade:** rebuild XCAF assemblies when they are read, not after every add ([#547](https://github.com/andymai/occt-wasm/issues/547)) ([798a857](https://github.com/andymai/occt-wasm/commit/798a8570a077dbc1a39606d7770b5159e5fa7103))

## [8.0.0](https://github.com/andymai/occt-wasm/compare/crate-v7.4.0...crate-v8.0.0) (2026-11-30)


### ⚠ BREAKING CHANGES

* **crate:** Mesh, MeshBatch, EdgeData, NurbsCurveData, ProjectionData and LabelInfo are #[non_exhaustive]. Code outside the crate cannot build one with a struct literal, and each pattern needs `..`. Mesh and EdgeData also have a new field for group positions.

### Features

* **crate:** mark returned data structs #[non_exhaustive] ([#537](https://github.com/andymai/occt-wasm/issues/537)) ([d4dcf7a](https://github.com/andymai/occt-wasm/commit/d4dcf7a1159e06adc58e6b279f48d642edadb190))
* **facade:** add a crate type and worker methods for the position queries ([#538](https://github.com/andymai/occt-wasm/issues/538)) ([ab436d5](https://github.com/andymai/occt-wasm/commit/ab436d59b7915625467c746884bb2ad81459dbf2))
* **facade:** name mesh and wireframe groups by position ([#533](https://github.com/andymai/occt-wasm/issues/533)) ([36c0ad8](https://github.com/andymai/occt-wasm/commit/36c0ad84eb52850d066a716876086b5f4b16672d))
* **facade:** name which sub-shapes hold each sub-shape, by position ([#536](https://github.com/andymai/occt-wasm/issues/536)) ([7cd7ffb](https://github.com/andymai/occt-wasm/commit/7cd7ffb27d2669a596784533532f142782a106a6))

## [7.4.0](https://github.com/andymai/occt-wasm/compare/crate-v7.3.6...crate-v7.4.0) (2026-11-30)


### Features

* **facade:** name a part's sub-shapes by position within a shape ([#525](https://github.com/andymai/occt-wasm/issues/525)) ([608ff8b](https://github.com/andymai/occt-wasm/commit/608ff8b02be1a740f8c4b192f845322cc75818ef))


### Bug Fixes

* **crate:** keep the mesh buffers sound after a failed mesh call ([#532](https://github.com/andymai/occt-wasm/issues/532)) ([315a5e4](https://github.com/andymai/occt-wasm/commit/315a5e47731e24bdaa4347a849cc1244d1fea624))
* **crate:** re-embed occt-wasm.wasm.br after [#525](https://github.com/andymai/occt-wasm/issues/525) ([#531](https://github.com/andymai/occt-wasm/issues/531)) ([4edbe61](https://github.com/andymai/occt-wasm/commit/4edbe61790026bb353b8212aac7cba9e062e79e9))

## [7.3.6](https://github.com/andymai/occt-wasm/compare/crate-v7.3.5...crate-v7.3.6) (2026-11-25)


### Bug Fixes

* **occt:** report a face invalid, not trap, when its wire polygon cannot be made denser ([#517](https://github.com/andymai/occt-wasm/issues/517)) ([5948c1c](https://github.com/andymai/occt-wasm/commit/5948c1c560fd1368c74b8a804151782b4426b5af))

## [7.3.5](https://github.com/andymai/occt-wasm/compare/crate-v7.3.4...crate-v7.3.5) (2026-11-24)


### Bug Fixes

* **occt:** bump submodule to V8.0.2 ([#512](https://github.com/andymai/occt-wasm/issues/512)) ([b17eecb](https://github.com/andymai/occt-wasm/commit/b17eecbb0d760497287fdb251935dfaacb9d0d33))

## [7.3.4](https://github.com/andymai/occt-wasm/compare/crate-v7.3.3...crate-v7.3.4) (2026-11-24)


### Bug Fixes

* **occt:** refuse, not trap, when a fillet outgrows the short edges at its ends ([#509](https://github.com/andymai/occt-wasm/issues/509)) ([364f99d](https://github.com/andymai/occt-wasm/commit/364f99dd01a74e73f5ece612bfe046fc49cd6848))

## [7.3.3](https://github.com/andymai/occt-wasm/compare/crate-v7.3.2...crate-v7.3.3) (2026-11-23)


### Bug Fixes

* **occt:** end a fillet on a line edge where the edge ends ([#506](https://github.com/andymai/occt-wasm/issues/506)) ([85ab222](https://github.com/andymai/occt-wasm/commit/85ab222cf22821e3fae1921a90a3a312923138e8))

## [7.3.2](https://github.com/andymai/occt-wasm/compare/crate-v7.3.1...crate-v7.3.2) (2026-11-23)


### Performance

* **occt:** find the stick vertices of two faces from an index ([#501](https://github.com/andymai/occt-wasm/issues/501)) ([fcb03e7](https://github.com/andymai/occt-wasm/commit/fcb03e73557f8cee2944e6f2253024c911e998e0))

## [7.3.1](https://github.com/andymai/occt-wasm/compare/crate-v7.3.0...crate-v7.3.1) (2026-11-22)


### Performance

* **facade:** give a ruled loft's straight edges a line ([#496](https://github.com/andymai/occt-wasm/issues/496)) ([815ea58](https://github.com/andymai/occt-wasm/commit/815ea58bc2361dc2efb0f217cb86e980b1cb692c))
* **occt:** solve a line against a plane and coaxial quadrics exactly ([#499](https://github.com/andymai/occt-wasm/issues/499)) ([33c249b](https://github.com/andymai/occt-wasm/commit/33c249bcfe42eca94a916f97b15207fe8865a0e3))

## [7.3.0](https://github.com/andymai/occt-wasm/compare/crate-v7.2.2...crate-v7.3.0) (2026-11-21)


### Features

* **facade:** unifySameDomainWithin, a same-domain merge within given tolerances ([#491](https://github.com/andymai/occt-wasm/issues/491)) ([1b40f77](https://github.com/andymai/occt-wasm/commit/1b40f7742395ddaefd92474779d6b7a4698413a4))


### Bug Fixes

* **crate:** re-embed occt-wasm.wasm.br after [#491](https://github.com/andymai/occt-wasm/issues/491) and [#492](https://github.com/andymai/occt-wasm/issues/492) ([#495](https://github.com/andymai/occt-wasm/issues/495)) ([c79d757](https://github.com/andymai/occt-wasm/commit/c79d7574a3f0ecfa3f1971405262e0a266afe7a8))

## [7.2.2](https://github.com/andymai/occt-wasm/compare/crate-v7.2.1...crate-v7.2.2) (2026-11-14)


### Bug Fixes

* **facade:** integrate swept and offset faces on their BSpline form ([#483](https://github.com/andymai/occt-wasm/issues/483)) ([9c6ad10](https://github.com/andymai/occt-wasm/commit/9c6ad105747f3d300fc6500375da54a30484e556))

## [7.2.1](https://github.com/andymai/occt-wasm/compare/crate-v7.2.0...crate-v7.2.1) (2026-11-09)


### Bug Fixes

* **crate:** keep a split face's pieces on one surface when merging on a copy ([#473](https://github.com/andymai/occt-wasm/issues/473)) ([e6fbef0](https://github.com/andymai/occt-wasm/commit/e6fbef0b30a87ca4573114f48e9b677c15e28ef8))

## [7.2.0](https://github.com/andymai/occt-wasm/compare/crate-v7.1.0...crate-v7.2.0) (2026-11-09)


### Features

* **facade:** threadGroove, a thread's groove built from its known curves ([#461](https://github.com/andymai/occt-wasm/issues/461)) ([e699dfc](https://github.com/andymai/occt-wasm/commit/e699dfc91120935b795adf42452361d143a691f3))


### Bug Fixes

* **facade:** keep threadGroove valid on wide threads and bad input ([#467](https://github.com/andymai/occt-wasm/issues/467)) ([cc6abe0](https://github.com/andymai/occt-wasm/commit/cc6abe074ad1194ac594afe8a0965c65725d8dc1))
* **facade:** line up a closed loop's sections in every loft ([#466](https://github.com/andymai/occt-wasm/issues/466)) ([11f815d](https://github.com/andymai/occt-wasm/commit/11f815d93d1562c34319a08a10cdb4bda00b1e77))
* **facade:** merge same-domain faces on a copy, not in place ([#463](https://github.com/andymai/occt-wasm/issues/463)) ([90c0636](https://github.com/andymai/occt-wasm/commit/90c06360fe72123b5e20c5d29dc94bc8326144cb))
* **facade:** rebuild a fuse that lost an operand with a fuzzy value ([#464](https://github.com/andymai/occt-wasm/issues/464)) ([45cb7d6](https://github.com/andymai/occt-wasm/commit/45cb7d63384c4b6114946451c2e94f4de4df127b))
