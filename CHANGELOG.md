# Changelog

## [5.33.1](https://github.com/andymai/occt-wasm/compare/v5.33.0...v5.33.1) (2027-01-02)


### Bug Fixes

* **occt:** give equal corners equal patches when a fillet is wider than the corner radius ([#732](https://github.com/andymai/occt-wasm/issues/732)) ([7483aa9](https://github.com/andymai/occt-wasm/commit/7483aa9fbab272a24846f7386feabf39ed6a84ac))
* **occt:** keep the vertex where the rims of two holes touch ([#735](https://github.com/andymai/occt-wasm/issues/735)) ([4f8e404](https://github.com/andymai/occt-wasm/commit/4f8e404d7dfa3a80b348c8afc4c13a5f08370907))

## [5.33.0](https://github.com/andymai/occt-wasm/compare/v5.32.1...v5.33.0) (2027-01-01)


### Features

* **facade:** add curve-on-surface, wire order, tolerance and degenerate edge methods ([#726](https://github.com/andymai/occt-wasm/issues/726)) ([2d2a482](https://github.com/andymai/occt-wasm/commit/2d2a4823ae3236f7851f15b7bb4cad347edd5abb))

## [5.32.1](https://github.com/andymai/occt-wasm/compare/v5.32.0...v5.32.1) (2027-01-01)


### Bug Fixes

* **facade:** do not put a point outside of a freeform solid inside it ([#718](https://github.com/andymai/occt-wasm/issues/718)) ([7d5318a](https://github.com/andymai/occt-wasm/commit/7d5318a85637fab62dc1a3dfca929d1fdea28af2))
* **facade:** find the nearest points of two curved faces ([#717](https://github.com/andymai/occt-wasm/issues/717)) ([6f9eddd](https://github.com/andymai/occt-wasm/commit/6f9edddbe2648f73e59a46c1f09f8179d925bb13))

## [5.32.0](https://github.com/andymai/occt-wasm/compare/v5.31.3...v5.32.0) (2026-12-31)


### Features

* **facade:** add closestPoints to get the two nearest points of two shapes ([#716](https://github.com/andymai/occt-wasm/issues/716)) ([f6c2419](https://github.com/andymai/occt-wasm/commit/f6c24195fafbc03f68ea68e32c42c1aa68bd95e9))


### Bug Fixes

* **booleans:** give an error where OCCT misses a curve between curved faces ([#713](https://github.com/andymai/occt-wasm/issues/713)) ([6220c0f](https://github.com/andymai/occt-wasm/commit/6220c0f8d157b2b4272dc8870ebeb6f63d98dd95))
* **facade:** round edges that lie next to a flat edge ([#707](https://github.com/andymai/occt-wasm/issues/707)) ([140705b](https://github.com/andymai/occt-wasm/commit/140705b4428d0cd2a79662356161c637182c2aa2))


### Performance

* **booleans:** make booleans with a screw thread fast again ([#709](https://github.com/andymai/occt-wasm/issues/709)) ([ff73abb](https://github.com/andymai/occt-wasm/commit/ff73abb40e89e41571dbe1426d835d2b1311e76e))

## [5.31.3](https://github.com/andymai/occt-wasm/compare/v5.31.2...v5.31.3) (2026-12-30)


### Bug Fixes

* **booleans:** give the results of 5.31.0 and still leave the operands alone ([#698](https://github.com/andymai/occt-wasm/issues/698)) ([7c4b1d1](https://github.com/andymai/occt-wasm/commit/7c4b1d13252fee42c5fffbf5e25a9cc26eba4fdf))

## [5.31.2](https://github.com/andymai/occt-wasm/compare/v5.31.1...v5.31.2) (2026-12-30)


### Bug Fixes

* **booleans:** accept correct booleans that the check refused ([#694](https://github.com/andymai/occt-wasm/issues/694)) ([90680b5](https://github.com/andymai/occt-wasm/commit/90680b52b56e6a8874428cb265b613c60f9cbb02)), refs [#693](https://github.com/andymai/occt-wasm/issues/693)

## [5.31.1](https://github.com/andymai/occt-wasm/compare/v5.31.0...v5.31.1) (2026-12-30)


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

## [5.31.0](https://github.com/andymai/occt-wasm/compare/v5.30.0...v5.31.0) (2026-12-28)


### Features

* **facade:** add a degree range, a tolerance and an x direction to three calls ([#660](https://github.com/andymai/occt-wasm/issues/660)) ([ec99638](https://github.com/andymai/occt-wasm/commit/ec996382ed512628b9f4c09dc54188282c3cc543))

## [5.30.0](https://github.com/andymai/occt-wasm/compare/v5.29.0...v5.30.0) (2026-12-27)


### Features

* **crate:** stop a call that passes an epoch deadline ([#650](https://github.com/andymai/occt-wasm/issues/650)) ([32d2541](https://github.com/andymai/occt-wasm/commit/32d25419e972123d0a4f82a21aa8d3acf37cad96))


### Bug Fixes

* **facade:** mesh a shape again when its stored mesh has a coarser angle ([#659](https://github.com/andymai/occt-wasm/issues/659)) ([4c43ad1](https://github.com/andymai/occt-wasm/commit/4c43ad139c7142bc9ec6cdb3871f336992af69a1))
* **ts:** accept each sub-shape kind that the kernel accepts ([#655](https://github.com/andymai/occt-wasm/issues/655)) ([c24fff2](https://github.com/andymai/occt-wasm/commit/c24fff21f605a659a8ad441393c95c918e26ad13))

## [5.29.0](https://github.com/andymai/occt-wasm/compare/v5.28.0...v5.29.0) (2026-12-26)


### Features

* **booleans:** add split options for BRepAlgoAPI_Splitter ([#648](https://github.com/andymai/occt-wasm/issues/648)) ([8c238f5](https://github.com/andymai/occt-wasm/commit/8c238f5abcecbcde9d8b40a8b534823312a4f9ad))
* **facade:** add threadGrooveWithTolerance to build a thread's groove within a tolerance ([#635](https://github.com/andymai/occt-wasm/issues/635)) ([25e6d44](https://github.com/andymai/occt-wasm/commit/25e6d44e8a5d5b876d4e83d0b50fa8f0fecbc552))
* **query:** add classifyPoint wrapping BRepClass3d_SolidClassifier ([#644](https://github.com/andymai/occt-wasm/issues/644)) ([41374de](https://github.com/andymai/occt-wasm/commit/41374dec0f9f9bbad7e3deb36929acf73d3e0e8a))


### Bug Fixes

* **crate:** require wasmtime 48.0.12 ([#637](https://github.com/andymai/occt-wasm/issues/637)) ([d5c250e](https://github.com/andymai/occt-wasm/commit/d5c250e9f3ae90b070baabd6a8ee0e5795bf589c))

## [5.28.0](https://github.com/andymai/occt-wasm/compare/v5.27.1...v5.28.0) (2026-12-15)


### Features

* **facade:** add conic curve construction and BSpline edit APIs ([#628](https://github.com/andymai/occt-wasm/issues/628)) ([57b3fdf](https://github.com/andymai/occt-wasm/commit/57b3fdf4260ac8c798b282136f615bf451b9331d))

## [5.27.1](https://github.com/andymai/occt-wasm/compare/v5.27.0...v5.27.1) (2026-12-14)


### Bug Fixes

* name Andy Aragon as the copyright holder in the license texts ([#625](https://github.com/andymai/occt-wasm/issues/625)) ([3b0d7e1](https://github.com/andymai/occt-wasm/commit/3b0d7e1a11650231450be2c5be31d7579c73fc6b))
* **occt:** keep a closed rim valid when a simplifying cut joins its arcs ([#624](https://github.com/andymai/occt-wasm/issues/624)) ([39c832b](https://github.com/andymai/occt-wasm/commit/39c832b964cea0905d35a6b4a304aa1125503e0c))
* **occt:** keep the result valid when a simplifying cut joins B-spline edges on a seam ([#609](https://github.com/andymai/occt-wasm/issues/609)) ([4ae2c89](https://github.com/andymai/occt-wasm/commit/4ae2c897dd13cb80716965090662df4e6986d4b4))
* **occt:** offset a filleted body whose offset faces have their own degenerated edges ([#626](https://github.com/andymai/occt-wasm/issues/626)) ([504c001](https://github.com/andymai/occt-wasm/commit/504c001cc436af4dc8122762cc98082a0b2caf2f))
* **ts:** check join types in the wrapper before they reach the facade ([#623](https://github.com/andymai/occt-wasm/issues/623)) ([6066416](https://github.com/andymai/occt-wasm/commit/60664163efae7db3a5798fbbdfdd9ed8dd952a98)), closes [#618](https://github.com/andymai/occt-wasm/issues/618)
* **ts:** read surfaceCurvature's values into the right fields ([#622](https://github.com/andymai/occt-wasm/issues/622)) ([5335709](https://github.com/andymai/occt-wasm/commit/5335709d4acafb29449162eb186c0abaacedee39)), closes [#619](https://github.com/andymai/occt-wasm/issues/619)
* **ts:** throw OutOfMemory when the WebAssembly memory cannot grow ([#621](https://github.com/andymai/occt-wasm/issues/621)) ([fb55a26](https://github.com/andymai/occt-wasm/commit/fb55a262c5e3ce5f60d57064568da36142d0f3ba))

## [5.27.0](https://github.com/andymai/occt-wasm/compare/v5.26.0...v5.27.0) (2026-12-08)


### Features

* **facade:** stretch a shape at a plane or behind a face ([#606](https://github.com/andymai/occt-wasm/issues/606)) ([b60a1ca](https://github.com/andymai/occt-wasm/commit/b60a1ca1faafd8e9421c94459296c11204a4fab0))


### Bug Fixes

* **deps:** bump serde_json to 1.0.157 ([#603](https://github.com/andymai/occt-wasm/issues/603)) ([505369e](https://github.com/andymai/occt-wasm/commit/505369eb4015e2c08341676a0519d732b9ce9420))

## [5.26.0](https://github.com/andymai/occt-wasm/compare/v5.25.1...v5.26.0) (2026-12-07)


### Features

* **facade:** offset selected faces of a solid (offsetFaces) ([#601](https://github.com/andymai/occt-wasm/issues/601)) ([56deb37](https://github.com/andymai/occt-wasm/commit/56deb3781319e1b10222a5731d878a481cd415fe))


### Bug Fixes

* **crate:** require wasmtime 48.0.11 ([#597](https://github.com/andymai/occt-wasm/issues/597)) ([a91f8b5](https://github.com/andymai/occt-wasm/commit/a91f8b5f3feed131787d933aa00b14f2991cc387))

## [5.25.1](https://github.com/andymai/occt-wasm/compare/v5.25.0...v5.25.1) (2026-12-06)


### Bug Fixes

* **facade:** find the face that a ray starts on in castRays ([#593](https://github.com/andymai/occt-wasm/issues/593)) ([73ec669](https://github.com/andymai/occt-wasm/commit/73ec669ed491e3da3801ec717e86722cc603f761))

## [5.25.0](https://github.com/andymai/occt-wasm/compare/v5.24.1...v5.25.0) (2026-12-06)


### Features

* **facade:** add castRays to cast many rays with one face intersector ([#590](https://github.com/andymai/occt-wasm/issues/590)) ([cdddedb](https://github.com/andymai/occt-wasm/commit/cdddedb4f517dfac20c8c02576f59ac173e68786))

## [5.24.1](https://github.com/andymai/occt-wasm/compare/v5.24.0...v5.24.1) (2026-12-02)


### Bug Fixes

* **facade:** build outward shells at concave edges, explain shell errors ([#586](https://github.com/andymai/occt-wasm/issues/586)) ([e012946](https://github.com/andymai/occt-wasm/commit/e012946c390d2214047fc565cff1e6c62cbd67cf))
* **facade:** name the exception when OCCT fails with no text ([#583](https://github.com/andymai/occt-wasm/issues/583)) ([64e84b2](https://github.com/andymai/occt-wasm/commit/64e84b2ecac12d6dd65afcb5429b78bbd35256c2))

## [5.24.0](https://github.com/andymai/occt-wasm/compare/v5.23.1...v5.24.0) (2026-12-02)


### Features

* **facade:** configure glTF export unit, name formats and UV export ([#578](https://github.com/andymai/occt-wasm/issues/578)) ([20d08de](https://github.com/andymai/occt-wasm/commit/20d08de0249659672ec209c30fbc50b6ecfa6d40)), closes [#579](https://github.com/andymai/occt-wasm/issues/579)

## [5.23.1](https://github.com/andymai/occt-wasm/compare/v5.23.0...v5.23.1) (2026-12-02)


### Bug Fixes

* **facade:** refuse an inward shell, offset or thicken that leaves no solid ([#574](https://github.com/andymai/occt-wasm/issues/574)) ([b4284be](https://github.com/andymai/occt-wasm/commit/b4284becd523f365d903b3fa3a367a2d848dbc1b))
* ship the RapidJSON license text in both packages ([#573](https://github.com/andymai/occt-wasm/issues/573)) ([6dec836](https://github.com/andymai/occt-wasm/commit/6dec836eb65639738f3b057c2501685c3ce936b2))

## [5.23.0](https://github.com/andymai/occt-wasm/compare/v5.22.4...v5.23.0) (2026-12-01)


### Features

* **facade:** add filletConcave to scoop a round channel along edges ([#568](https://github.com/andymai/occt-wasm/issues/568)) ([a669787](https://github.com/andymai/occt-wasm/commit/a6697877982eb0b9a04ff24e5c6b8d004f7c73f6))

## [5.22.4](https://github.com/andymai/occt-wasm/compare/v5.22.3...v5.22.4) (2026-12-01)


### Bug Fixes

* **facade:** fillet correctly after generalTransform ([#564](https://github.com/andymai/occt-wasm/issues/564)) ([703699a](https://github.com/andymai/occt-wasm/commit/703699a84568b44bfb65621c4abf0619b181a586)), closes [#552](https://github.com/andymai/occt-wasm/issues/552)

## [5.22.3](https://github.com/andymai/occt-wasm/compare/v5.22.2...v5.22.3) (2026-12-01)


### Bug Fixes

* **facade:** refuse empty offsets and return thick solids the right way out ([#560](https://github.com/andymai/occt-wasm/issues/560)) ([20aed60](https://github.com/andymai/occt-wasm/commit/20aed605e6503a422e63366d422d761dc7c7d63d)), closes [#553](https://github.com/andymai/occt-wasm/issues/553)

## [5.22.2](https://github.com/andymai/occt-wasm/compare/v5.22.1...v5.22.2) (2026-12-01)


### Bug Fixes

* **facade:** refuse broken fillet and chamfer results ([#557](https://github.com/andymai/occt-wasm/issues/557)) ([007a6ca](https://github.com/andymai/occt-wasm/commit/007a6ca972743622ff7af3a2056550a9c0df0cce)), closes [#551](https://github.com/andymai/occt-wasm/issues/551)

## [5.22.1](https://github.com/andymai/occt-wasm/compare/v5.22.0...v5.22.1) (2026-12-01)


### Bug Fixes

* **facade:** place a compound around one shape as that shape in addChild ([#554](https://github.com/andymai/occt-wasm/issues/554)) ([4ed8adc](https://github.com/andymai/occt-wasm/commit/4ed8adcdc010e94ac444510271c25302840d6e75))

## [5.22.0](https://github.com/andymai/occt-wasm/compare/v5.21.0...v5.22.0) (2026-12-01)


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

## [5.21.0](https://github.com/andymai/occt-wasm/compare/v5.20.0...v5.21.0) (2026-11-30)


### Features

* **facade:** add a crate type and worker methods for the position queries ([#538](https://github.com/andymai/occt-wasm/issues/538)) ([ab436d5](https://github.com/andymai/occt-wasm/commit/ab436d59b7915625467c746884bb2ad81459dbf2))

## [5.20.0](https://github.com/andymai/occt-wasm/compare/v5.19.0...v5.20.0) (2026-11-30)


### Features

* **facade:** name mesh and wireframe groups by position ([#533](https://github.com/andymai/occt-wasm/issues/533)) ([36c0ad8](https://github.com/andymai/occt-wasm/commit/36c0ad84eb52850d066a716876086b5f4b16672d))
* **facade:** name which sub-shapes hold each sub-shape, by position ([#536](https://github.com/andymai/occt-wasm/issues/536)) ([7cd7ffb](https://github.com/andymai/occt-wasm/commit/7cd7ffb27d2669a596784533532f142782a106a6))

## [5.19.0](https://github.com/andymai/occt-wasm/compare/v5.18.6...v5.19.0) (2026-11-30)


### Features

* **facade:** name a part's sub-shapes by position within a shape ([#525](https://github.com/andymai/occt-wasm/issues/525)) ([608ff8b](https://github.com/andymai/occt-wasm/commit/608ff8b02be1a740f8c4b192f845322cc75818ef))


### Bug Fixes

* **crate:** keep the mesh buffers sound after a failed mesh call ([#532](https://github.com/andymai/occt-wasm/issues/532)) ([315a5e4](https://github.com/andymai/occt-wasm/commit/315a5e47731e24bdaa4347a849cc1244d1fea624))

## [5.18.6](https://github.com/andymai/occt-wasm/compare/v5.18.5...v5.18.6) (2026-11-25)


### Bug Fixes

* **occt:** report a face invalid, not trap, when its wire polygon cannot be made denser ([#517](https://github.com/andymai/occt-wasm/issues/517)) ([5948c1c](https://github.com/andymai/occt-wasm/commit/5948c1c560fd1368c74b8a804151782b4426b5af))

## [5.18.5](https://github.com/andymai/occt-wasm/compare/v5.18.4...v5.18.5) (2026-11-24)


### Bug Fixes

* **occt:** bump submodule to V8.0.2 ([#512](https://github.com/andymai/occt-wasm/issues/512)) ([b17eecb](https://github.com/andymai/occt-wasm/commit/b17eecbb0d760497287fdb251935dfaacb9d0d33))

## [5.18.4](https://github.com/andymai/occt-wasm/compare/v5.18.3...v5.18.4) (2026-11-24)


### Bug Fixes

* **occt:** refuse, not trap, when a fillet outgrows the short edges at its ends ([#509](https://github.com/andymai/occt-wasm/issues/509)) ([364f99d](https://github.com/andymai/occt-wasm/commit/364f99dd01a74e73f5ece612bfe046fc49cd6848))

## [5.18.3](https://github.com/andymai/occt-wasm/compare/v5.18.2...v5.18.3) (2026-11-23)


### Bug Fixes

* **occt:** end a fillet on a line edge where the edge ends ([#506](https://github.com/andymai/occt-wasm/issues/506)) ([85ab222](https://github.com/andymai/occt-wasm/commit/85ab222cf22821e3fae1921a90a3a312923138e8))

## [5.18.2](https://github.com/andymai/occt-wasm/compare/v5.18.1...v5.18.2) (2026-11-23)


### Performance

* **occt:** find the stick vertices of two faces from an index ([#501](https://github.com/andymai/occt-wasm/issues/501)) ([fcb03e7](https://github.com/andymai/occt-wasm/commit/fcb03e73557f8cee2944e6f2253024c911e998e0))

## [5.18.1](https://github.com/andymai/occt-wasm/compare/v5.18.0...v5.18.1) (2026-11-22)


### Performance

* **facade:** give a ruled loft's straight edges a line ([#496](https://github.com/andymai/occt-wasm/issues/496)) ([815ea58](https://github.com/andymai/occt-wasm/commit/815ea58bc2361dc2efb0f217cb86e980b1cb692c))
* **occt:** solve a line against a plane and coaxial quadrics exactly ([#499](https://github.com/andymai/occt-wasm/issues/499)) ([33c249b](https://github.com/andymai/occt-wasm/commit/33c249bcfe42eca94a916f97b15207fe8865a0e3))

## [5.18.0](https://github.com/andymai/occt-wasm/compare/v5.17.2...v5.18.0) (2026-11-21)


### Features

* **facade:** report history by sub-shape position beside the hashes ([#492](https://github.com/andymai/occt-wasm/issues/492)) ([93eaa42](https://github.com/andymai/occt-wasm/commit/93eaa4203f0f177de6dc0ebc57810a7a5caafb11))
* **facade:** unifySameDomainWithin, a same-domain merge within given tolerances ([#491](https://github.com/andymai/occt-wasm/issues/491)) ([1b40f77](https://github.com/andymai/occt-wasm/commit/1b40f7742395ddaefd92474779d6b7a4698413a4))


### Bug Fixes

* **facade:** pass heap addresses to JavaScript unsigned ([#490](https://github.com/andymai/occt-wasm/issues/490)) ([dbaa876](https://github.com/andymai/occt-wasm/commit/dbaa8767a1dfc7bb54151b15df1d4e249b1a1f84))

## [5.17.2](https://github.com/andymai/occt-wasm/compare/v5.17.1...v5.17.2) (2026-11-14)


### Bug Fixes

* **facade:** integrate swept and offset faces on their BSpline form ([#483](https://github.com/andymai/occt-wasm/issues/483)) ([9c6ad10](https://github.com/andymai/occt-wasm/commit/9c6ad105747f3d300fc6500375da54a30484e556))

## [5.17.1](https://github.com/andymai/occt-wasm/compare/v5.17.0...v5.17.1) (2026-11-09)


### Bug Fixes

* **crate:** keep a split face's pieces on one surface when merging on a copy ([#473](https://github.com/andymai/occt-wasm/issues/473)) ([e6fbef0](https://github.com/andymai/occt-wasm/commit/e6fbef0b30a87ca4573114f48e9b677c15e28ef8))
* **facade:** keep a split face's pieces on one surface when merging on a copy ([#471](https://github.com/andymai/occt-wasm/issues/471)) ([85def8d](https://github.com/andymai/occt-wasm/commit/85def8d87763b9f897945733259faedeb59e4cdd))

## [5.17.0](https://github.com/andymai/occt-wasm/compare/v5.16.0...v5.17.0) (2026-11-09)


### Features

* **facade:** SweepMode.Parallel, a sweep that keeps the section as drawn ([#458](https://github.com/andymai/occt-wasm/issues/458)) ([85e365d](https://github.com/andymai/occt-wasm/commit/85e365d79b67f7893c5a4e6564faf8bb931c0df0))
* **facade:** threadGroove, a thread's groove built from its known curves ([#461](https://github.com/andymai/occt-wasm/issues/461)) ([e699dfc](https://github.com/andymai/occt-wasm/commit/e699dfc91120935b795adf42452361d143a691f3))


### Bug Fixes

* **facade:** keep threadGroove valid on wide threads and bad input ([#467](https://github.com/andymai/occt-wasm/issues/467)) ([cc6abe0](https://github.com/andymai/occt-wasm/commit/cc6abe074ad1194ac594afe8a0965c65725d8dc1))
* **facade:** line up a closed loft's sections so ThruSections cannot twist them ([#459](https://github.com/andymai/occt-wasm/issues/459)) ([0c760a2](https://github.com/andymai/occt-wasm/commit/0c760a25fac7462a3b3561b5342e30d7a195f686))
* **facade:** line up a closed loop's sections in every loft ([#466](https://github.com/andymai/occt-wasm/issues/466)) ([11f815d](https://github.com/andymai/occt-wasm/commit/11f815d93d1562c34319a08a10cdb4bda00b1e77))
* **facade:** merge same-domain faces on a copy, not in place ([#463](https://github.com/andymai/occt-wasm/issues/463)) ([90c0636](https://github.com/andymai/occt-wasm/commit/90c06360fe72123b5e20c5d29dc94bc8326144cb))
* **facade:** rebuild a fuse that lost an operand with a fuzzy value ([#464](https://github.com/andymai/occt-wasm/issues/464)) ([45cb7d6](https://github.com/andymai/occt-wasm/commit/45cb7d63384c4b6114946451c2e94f4de4df127b))

## [5.16.0](https://github.com/andymai/occt-wasm/compare/v5.15.0...v5.16.0) (2026-11-07)


### Features

* **facade:** read exact curve and surface parameters ([#454](https://github.com/andymai/occt-wasm/issues/454)) ([dd5807e](https://github.com/andymai/occt-wasm/commit/dd5807e46e32d34f970471f65d2a5b8b08130507))
* **facade:** report history for extrude, revolve, pipe, sweep and loft ([#456](https://github.com/andymai/occt-wasm/issues/456)) ([184d2f7](https://github.com/andymai/occt-wasm/commit/184d2f76cf8b592031e91ea87ba98d66e2da73ba))

## [5.15.0](https://github.com/andymai/occt-wasm/compare/v5.14.0...v5.15.0) (2026-11-02)


### Features

* **facade:** build B-spline surfaces from poles and knots ([#446](https://github.com/andymai/occt-wasm/issues/446)) ([ea0b576](https://github.com/andymai/occt-wasm/commit/ea0b5768dc5f486527083e42823553c3f96db201))

## [5.14.0](https://github.com/andymai/occt-wasm/compare/v5.13.0...v5.14.0) (2026-11-02)


### Features

* **crate:** report edge history in EvolutionData ([#443](https://github.com/andymai/occt-wasm/issues/443)) ([6205b6a](https://github.com/andymai/occt-wasm/commit/6205b6aa1d8c35ed23887aebc32552a8066cc163))

## [5.13.0](https://github.com/andymai/occt-wasm/compare/v5.12.0...v5.13.0) (2026-11-02)


### Features

* **facade:** report edge history in EvolutionData ([#439](https://github.com/andymai/occt-wasm/issues/439)) ([dfb778e](https://github.com/andymai/occt-wasm/commit/dfb778eddb48963fcba55262ef9300eba2c05de1))

## [5.12.0](https://github.com/andymai/occt-wasm/compare/v5.11.1...v5.12.0) (2026-11-02)


### Features

* **facade:** add fillSurface and edgeOnSurface ([#440](https://github.com/andymai/occt-wasm/issues/440)) ([d2fe858](https://github.com/andymai/occt-wasm/commit/d2fe8589ae87e8bfe69821fcbc31e75e9a2c5f37))

## [5.11.1](https://github.com/andymai/occt-wasm/compare/v5.11.0...v5.11.1) (2026-10-31)


### Bug Fixes

* **facade:** let a per-edge fillet radius run out to 0 at an open end ([#436](https://github.com/andymai/occt-wasm/issues/436)) ([35f6db9](https://github.com/andymai/occt-wasm/commit/35f6db9c6e4074f978657ddd640531949286f802))

## [5.11.0](https://github.com/andymai/occt-wasm/compare/v5.10.0...v5.11.0) (2026-10-30)


### Features

* **facade:** add chamferDistAnglesWithHistory ([68395b6](https://github.com/andymai/occt-wasm/commit/68395b621f0a36e2bd6d74483949f8833a994fe3))


### Bug Fixes

* **facade:** accept distance-angle chamfers restated from the other face ([68395b6](https://github.com/andymai/occt-wasm/commit/68395b621f0a36e2bd6d74483949f8833a994fe3))


### Performance

* **facade:** restate a contour's distance-angle chamfer only once ([68395b6](https://github.com/andymai/occt-wasm/commit/68395b621f0a36e2bd6d74483949f8833a994fe3))

## [5.10.0](https://github.com/andymai/occt-wasm/compare/v5.9.0...v5.10.0) (2026-10-29)


### Features

* **facade:** choose the STEP application protocol on export ([#431](https://github.com/andymai/occt-wasm/issues/431)) ([7182b63](https://github.com/andymai/occt-wasm/commit/7182b633cdd181aac08aec6e710d1c21de055a68))


### Bug Fixes

* **crate:** drop zstd from the crate and clear the OSV scan ([#429](https://github.com/andymai/occt-wasm/issues/429)) ([8eb21b8](https://github.com/andymai/occt-wasm/commit/8eb21b8b5789ae909e643277886a1a371a676881))

## [5.9.0](https://github.com/andymai/occt-wasm/compare/v5.8.1...v5.9.0) (2026-10-29)


### Features

* **facade:** add per-edge fillets, multi-face draft, and STEP units ([1a50868](https://github.com/andymai/occt-wasm/commit/1a50868db83d2ad72f6bd0c0a83b198a1cb83dba))


### Bug Fixes

* **facade:** bound and measure BSpline and Bezier faces exactly ([1a50868](https://github.com/andymai/occt-wasm/commit/1a50868db83d2ad72f6bd0c0a83b198a1cb83dba))
* **facade:** store XCAF colors as sRGB and names as UTF-8 ([1a50868](https://github.com/andymai/occt-wasm/commit/1a50868db83d2ad72f6bd0c0a83b198a1cb83dba))

## [5.8.1](https://github.com/andymai/occt-wasm/compare/v5.8.0...v5.8.1) (2026-10-25)


### Bug Fixes

* **facade:** reject a fillet or chamfer repair that leaves no solid ([#420](https://github.com/andymai/occt-wasm/issues/420)) ([60037cf](https://github.com/andymai/occt-wasm/commit/60037cf0f818a127a0d87e4c80d794efa36add12))

## [5.8.0](https://github.com/andymai/occt-wasm/compare/v5.7.1...v5.8.0) (2026-10-23)


### Features

* **facade:** name the faulty edges of a failed fillet or chamfer ([#416](https://github.com/andymai/occt-wasm/issues/416)) ([6971483](https://github.com/andymai/occt-wasm/commit/697148335125db69e93b7b96981c56b7627523eb))
* **ts:** accept the Emscripten module factory in OcctKernel.init ([#414](https://github.com/andymai/occt-wasm/issues/414)) ([852e37a](https://github.com/andymai/occt-wasm/commit/852e37ac9fa747bbc487ac0803e1dd8cbbcab1e8))

## [5.7.1](https://github.com/andymai/occt-wasm/compare/v5.7.0...v5.7.1) (2026-10-12)


### Bug Fixes

* **facade:** restore the WASM stack and free exceptions when a call throws ([#401](https://github.com/andymai/occt-wasm/issues/401)) ([1d87e84](https://github.com/andymai/occt-wasm/commit/1d87e84c71cb1d4e9bf3ef1490890e7e2174416a)), closes [#400](https://github.com/andymai/occt-wasm/issues/400)

## [5.7.0](https://github.com/andymai/occt-wasm/compare/v5.6.2...v5.7.0) (2026-10-11)


### Features

* **crate:** build kernels from a compiled module, under a memory limit ([#396](https://github.com/andymai/occt-wasm/issues/396)) ([02dfbc7](https://github.com/andymai/occt-wasm/commit/02dfbc745afffcdd05433a5da9869ffbea464598))
* **facade:** export binary BREP and glTF as bytes ([#397](https://github.com/andymai/occt-wasm/issues/397)) ([8dc2d1b](https://github.com/andymai/occt-wasm/commit/8dc2d1b310a3794a8070d9b4b77c314978e28765))

## [5.6.2](https://github.com/andymai/occt-wasm/compare/v5.6.1...v5.6.2) (2026-10-11)


### Bug Fixes

* **crate:** make STEP and STL I/O work in the WASI kernel ([#394](https://github.com/andymai/occt-wasm/issues/394)) ([b3c3ab5](https://github.com/andymai/occt-wasm/commit/b3c3ab5832fffd46b76f55ee529552f12d3a0b97))

## [5.6.1](https://github.com/andymai/occt-wasm/compare/v5.6.0...v5.6.1) (2026-10-07)


### Bug Fixes

* **facade:** share geometry when dropping the generalTransform mesh ([#389](https://github.com/andymai/occt-wasm/issues/389)) ([ea1ac78](https://github.com/andymai/occt-wasm/commit/ea1ac78533a3d409e00295e8a3e6dafe2b5efab7))
* **generalTransform:** drop cached triangulation to avoid double-applied TopLoc ([#387](https://github.com/andymai/occt-wasm/issues/387)) ([155a6d1](https://github.com/andymai/occt-wasm/commit/155a6d199255bd0997d11f05153d78513c161acf))

## [5.6.0](https://github.com/andymai/occt-wasm/compare/v5.5.1...v5.6.0) (2026-10-03)


### Features

* **facade:** booleanOp with glue, fuzzy, simplify and n-way history ([#385](https://github.com/andymai/occt-wasm/issues/385)) ([2ff1466](https://github.com/andymai/occt-wasm/commit/2ff1466d8e3cb5ae8a9997b420db9f580c365c83))

## [5.5.1](https://github.com/andymai/occt-wasm/compare/v5.5.0...v5.5.1) (2026-10-03)


### Performance

* **facade:** build two-operand booleans once ([#383](https://github.com/andymai/occt-wasm/issues/383)) ([99f200f](https://github.com/andymai/occt-wasm/commit/99f200f0327bcaa1831ef170b7df94c84e613a8e))

## [5.5.0](https://github.com/andymai/occt-wasm/compare/v5.4.1...v5.5.0) (2026-10-01)


### Features

* **ts:** toPNG / toMultiviewPNG, and gnomon labels clear of their arms ([#378](https://github.com/andymai/occt-wasm/issues/378)) ([ce791a1](https://github.com/andymai/occt-wasm/commit/ce791a1767383e51b206132a9c74a8bd51309ed6))


### Performance

* **facade:** stop XCAF documents linking OCCT's viewer code ([#379](https://github.com/andymai/occt-wasm/issues/379)) ([bda4012](https://github.com/andymai/occt-wasm/commit/bda40127495723725c02e49ad448b60bd0446d3c))

## [5.4.1](https://github.com/andymai/occt-wasm/compare/v5.4.0...v5.4.1) (2026-09-30)


### Bug Fixes

* **crate:** instantiate the embedded kernel, test the join methods ([#371](https://github.com/andymai/occt-wasm/issues/371)) ([badfd43](https://github.com/andymai/occt-wasm/commit/badfd4338988c109815e36a93b29f5e2cc756ba7))
* **ts:** translate JoinType to the raw code in offsetWire2D ([#369](https://github.com/andymai/occt-wasm/issues/369)) ([275e9a7](https://github.com/andymai/occt-wasm/commit/275e9a732a316dd2a188f5fb2fea99d08d7fe53b))

## [5.4.0](https://github.com/andymai/occt-wasm/compare/v5.3.5...v5.4.0) (2026-09-29)


### Features

* **facade:** join type for shellWithHistory and offsetWithHistory ([#368](https://github.com/andymai/occt-wasm/issues/368)) ([f9c2dfa](https://github.com/andymai/occt-wasm/commit/f9c2dfa949487585f9002dff60678767c2f1c5b4))
* **facade:** selectable join type for shell and offset ([#366](https://github.com/andymai/occt-wasm/issues/366)) ([90b2b0a](https://github.com/andymai/occt-wasm/commit/90b2b0acf31c0705743a6d45aea422b558594598))

## [5.3.5](https://github.com/andymai/occt-wasm/compare/v5.3.4...v5.3.5) (2026-09-21)


### Bug Fixes

* **ci:** move the npm post-js out of the excluded scripts directory ([#360](https://github.com/andymai/occt-wasm/issues/360)) ([00e8e32](https://github.com/andymai/occt-wasm/commit/00e8e320667d94ee0e1c2fd61e1c2beaf58a63f0))

## [5.3.4](https://github.com/andymai/occt-wasm/compare/v5.3.3...v5.3.4) (2026-09-21)


### Bug Fixes

* **crate:** make the shape-list methods return usable handles ([#354](https://github.com/andymai/occt-wasm/issues/354)) ([7754e80](https://github.com/andymai/occt-wasm/commit/7754e80a5d6acd3865915293367b28c059a3934b))

## [5.3.3](https://github.com/andymai/occt-wasm/compare/v5.3.2...v5.3.3) (2026-09-21)


### Bug Fixes

* **facade:** release partial batch results when a later item fails ([#350](https://github.com/andymai/occt-wasm/issues/350)) ([755b99c](https://github.com/andymai/occt-wasm/commit/755b99ce5c2dc1c123fbbc0391befd1697fd82a4))
* **facade:** surface an unbuildable fillet as an error, not a WASM trap ([#352](https://github.com/andymai/occt-wasm/issues/352)) ([a9049aa](https://github.com/andymai/occt-wasm/commit/a9049aac77aa9f312b24bab7ff175b02d3430563))

## [5.3.2](https://github.com/andymai/occt-wasm/compare/v5.3.1...v5.3.2) (2026-09-18)


### Bug Fixes

* **facade:** guard temp-file readback size and null sewn shapes ([#343](https://github.com/andymai/occt-wasm/issues/343)) ([1c78374](https://github.com/andymai/occt-wasm/commit/1c78374243a65858cb352442f25e6fa4f20cbe4e))

## [5.3.1](https://github.com/andymai/occt-wasm/compare/v5.3.0...v5.3.1) (2026-09-18)


### Bug Fixes

* **facade:** offsetWire2D fails on a wire made of a single edge ([#338](https://github.com/andymai/occt-wasm/issues/338)) ([4831d54](https://github.com/andymai/occt-wasm/commit/4831d54fbae73e6e7e68ba38b0ce0d9d550932e7))
* **facade:** queryBatch and draftPrism read a triangulation-dependent bbox ([#337](https://github.com/andymai/occt-wasm/issues/337)) ([65201ad](https://github.com/andymai/occt-wasm/commit/65201ad9fb21f105fb2def0b4795553daee6ac85))

## [5.3.0](https://github.com/andymai/occt-wasm/compare/v5.2.0...v5.3.0) (2026-09-17)


### Features

* **facade:** source wireframe edges from the stored triangulation ([#335](https://github.com/andymai/occt-wasm/issues/335)) ([988f6b7](https://github.com/andymai/occt-wasm/commit/988f6b765df545f59e6e6c1238be21b349191092))

## [5.2.0](https://github.com/andymai/occt-wasm/compare/v5.1.1...v5.2.0) (2026-09-17)


### Features

* **facade:** sectionPlane sections a shape with an unbounded plane ([#332](https://github.com/andymai/occt-wasm/issues/332)) ([e8c9b5d](https://github.com/andymai/occt-wasm/commit/e8c9b5d8a995cffe5afd5fc02d836bd0f64c80f3))


### Bug Fixes

* **svg:** front/side views collapsed to a line and hidden lines were inverted ([#333](https://github.com/andymai/occt-wasm/issues/333)) ([5d4862f](https://github.com/andymai/occt-wasm/commit/5d4862f080926f16e8e0d7c8e9e3ddeac9bd9f46))

## [5.1.1](https://github.com/andymai/occt-wasm/compare/v5.1.0...v5.1.1) (2026-09-16)


### Bug Fixes

* **crate:** make the XCAF API callable with a DocumentHandle ([#325](https://github.com/andymai/occt-wasm/issues/325)) ([0cbba43](https://github.com/andymai/occt-wasm/commit/0cbba436b5e33b96c50fb7b85cf6e9a6f1ac8b7f))
* **xcaf:** turn a part into an assembly when it takes children ([#326](https://github.com/andymai/occt-wasm/issues/326)) ([e8d730d](https://github.com/andymai/occt-wasm/commit/e8d730db71ff62d6a4e7c89a28a546275fd87ee5))

## [5.1.0](https://github.com/andymai/occt-wasm/compare/v5.0.0...v5.1.0) (2026-09-16)


### Features

* add a loose mode to getBoundingBox ([#318](https://github.com/andymai/occt-wasm/issues/318)) ([8292a3f](https://github.com/andymai/occt-wasm/commit/8292a3fa86078389fcbba59309bab01606ec02da))
* **xcaf:** resolve component references and named sub-shapes ([#322](https://github.com/andymai/occt-wasm/issues/322)) ([758f41d](https://github.com/andymai/occt-wasm/commit/758f41d9d2144237c9b60d70878b2a10cbebe07d))


### Bug Fixes

* **facade:** flip mesh normals on reversed faces ([#317](https://github.com/andymai/occt-wasm/issues/317)) ([e51d4d0](https://github.com/andymai/occt-wasm/commit/e51d4d069d1f2cdf57bc935c4e8bd9a5fba69c8a))

## [5.0.0](https://github.com/andymai/occt-wasm/compare/v4.4.0...v5.0.0) (2026-09-10)


### ⚠ BREAKING CHANGES

* **ts:** exportStl returns Uint8Array for binary output (the default) and string only for `ascii: true`; the overloads type both. importStl accepts a Uint8Array and passes bytes through untouched.

### Bug Fixes

* **ts:** carry binary STL as bytes instead of UTF-8 strings ([#305](https://github.com/andymai/occt-wasm/issues/305)) ([#308](https://github.com/andymai/occt-wasm/issues/308)) ([3fe8749](https://github.com/andymai/occt-wasm/commit/3fe87498b5de2c4dc10e52990723c06c66ac49f0))
* **xtask:** raise the WASM stack to 8 MB ([#306](https://github.com/andymai/occt-wasm/issues/306)) ([#307](https://github.com/andymai/occt-wasm/issues/307)) ([a9510ed](https://github.com/andymai/occt-wasm/commit/a9510ed71a145edecebf26d1101a8cdc2bcd692e))

## [4.4.0](https://github.com/andymai/occt-wasm/compare/v4.3.5...v4.4.0) (2026-09-03)


### Features

* **facade:** add chamferAsymmetric (two-distance chamfer) ([#299](https://github.com/andymai/occt-wasm/issues/299)) ([#303](https://github.com/andymai/occt-wasm/issues/303)) ([dd0b296](https://github.com/andymai/occt-wasm/commit/dd0b2963f0b4576addd9152bc4e42beb241886fa))

## [4.3.5](https://github.com/andymai/occt-wasm/compare/v4.3.4...v4.3.5) (2026-09-03)


### Bug Fixes

* **facade:** validate fillet/chamfer results, repair or reject invalid solids ([#300](https://github.com/andymai/occt-wasm/issues/300)) ([#301](https://github.com/andymai/occt-wasm/issues/301)) ([66a200a](https://github.com/andymai/occt-wasm/commit/66a200a75e116d0aaf8cc67f9ab0f7cb1d06ed0c))

## [4.3.4](https://github.com/andymai/occt-wasm/compare/v4.3.3...v4.3.4) (2026-09-03)


### Bug Fixes

* **build:** drop -flto to stop the release-only heap corruption ([#293](https://github.com/andymai/occt-wasm/issues/293)) ([#298](https://github.com/andymai/occt-wasm/issues/298)) ([3022223](https://github.com/andymai/occt-wasm/commit/3022223ed2fb8236172fda404693443a5a5d58c5))
* **docker:** copy README, examples, and benchmarks before the test step ([#289](https://github.com/andymai/occt-wasm/issues/289)) ([260e1a1](https://github.com/andymai/occt-wasm/commit/260e1a15a19959dcd7c15873bb605b5e92bb5cac))
* **facade:** unwrap the singleton compound fillet/chamfer returns ([#288](https://github.com/andymai/occt-wasm/issues/288)) ([00d94f4](https://github.com/andymai/occt-wasm/commit/00d94f4a3a2ba43164fdece1f102a0a8e5e79dd9))

## [4.3.3](https://github.com/andymai/occt-wasm/compare/v4.3.2...v4.3.3) (2026-09-02)


### Bug Fixes

* **facade:** make fuseAll a true n-way union ([#290](https://github.com/andymai/occt-wasm/issues/290)) ([a1ae172](https://github.com/andymai/occt-wasm/commit/a1ae172cedf28fc30f6fbc8efd88f9c2b84ef479))

## [4.3.2](https://github.com/andymai/occt-wasm/compare/v4.3.1...v4.3.2) (2026-08-22)


### Bug Fixes

* **facade:** route wireframe deflection into the curvature slot ([#283](https://github.com/andymai/occt-wasm/issues/283)) ([9144995](https://github.com/andymai/occt-wasm/commit/9144995899eadea59f678f53e59dc1fb2bdedf4f))

## [4.3.1](https://github.com/andymai/occt-wasm/compare/v4.3.0...v4.3.1) (2026-08-16)


### Bug Fixes

* **ts:** let bundlers resolve the Emscripten glue import ([#275](https://github.com/andymai/occt-wasm/issues/275)) ([5737231](https://github.com/andymai/occt-wasm/commit/57372314d0001f81e7ed911014f3ece925a2e2c7))

## [4.3.0](https://github.com/andymai/occt-wasm/compare/v4.2.0...v4.3.0) (2026-08-09)


### Features

* **facade:** add makeHelixWireHanded and build the helix 3D curve ([#269](https://github.com/andymai/occt-wasm/issues/269)) ([a893a5c](https://github.com/andymai/occt-wasm/commit/a893a5c8fa773d871bbeb7e1b1b1f40ac6e5a6e7))

## [4.2.0](https://github.com/andymai/occt-wasm/compare/v4.1.0...v4.2.0) (2026-08-08)


### Features

* **facade:** add sweepFull with law, support and approximation budget ([#266](https://github.com/andymai/occt-wasm/issues/266)) ([abae1d0](https://github.com/andymai/occt-wasm/commit/abae1d0a8da5d9022cd72c7d92db858422af8275))


### Bug Fixes

* **deps:** bump nanoid past GHSA-2v37-7h3g-55p8 ([#265](https://github.com/andymai/occt-wasm/issues/265)) ([0a0f569](https://github.com/andymai/occt-wasm/commit/0a0f569ff02a03b3bad69077377d218349e9c812))

## [4.1.0](https://github.com/andymai/occt-wasm/compare/v4.0.0...v4.1.0) (2026-08-08)


### Features

* **facade:** add sweepAdvanced with profile contact, correction, and tolerances ([#263](https://github.com/andymai/occt-wasm/issues/263)) ([70495ee](https://github.com/andymai/occt-wasm/commit/70495ee8fdd2aa739090b7b250b80ad820511108))

## [4.0.0](https://github.com/andymai/occt-wasm/compare/v3.8.4...v4.0.0) (2026-08-07)


### ⚠ BREAKING CHANGES

* **facade:** SweepMode.Auxiliary now matches spine and guide by parameter rather than by curvilinear abscissa. Pass `{ curvilinearEquivalence: true }` to restore the old behaviour.

### Bug Fixes

* **deps:** bump js-yaml past GHSA-5p4m-2wfm-xmqj ([#260](https://github.com/andymai/occt-wasm/issues/260)) ([8827948](https://github.com/andymai/occt-wasm/commit/88279482d7cfc8176fb342d7ea67f296ae743839))
* **facade:** stop forcing curvilinear equivalence on auxiliary sweeps ([#259](https://github.com/andymai/occt-wasm/issues/259)) ([8b34316](https://github.com/andymai/occt-wasm/commit/8b34316f9a91a33a39594fef0ceb16ddacdcc71f))

## [3.8.4](https://github.com/andymai/occt-wasm/compare/v3.8.3...v3.8.4) (2026-08-07)


### Bug Fixes

* **deps:** bump fast-uri past GHSA-7p8r-x3mc-p8w7 ([#252](https://github.com/andymai/occt-wasm/issues/252)) ([1eeeb13](https://github.com/andymai/occt-wasm/commit/1eeeb13b71d9d5f7e052389359bda09d93d16168))

## [3.8.3](https://github.com/andymai/occt-wasm/compare/v3.8.2...v3.8.3) (2026-08-03)


### Bug Fixes

* **deps:** bump wasmtime to 46.0.2 past RUSTSEC-2026-0222/0223 ([#240](https://github.com/andymai/occt-wasm/issues/240)) ([c219451](https://github.com/andymai/occt-wasm/commit/c219451feb6d86aa3cec823d044ef112305e6761))
* **facade:** use OCCT defeaturing API ([#242](https://github.com/andymai/occt-wasm/issues/242)) ([f4c96e7](https://github.com/andymai/occt-wasm/commit/f4c96e7dc847002c74ff6d8a5819b12ef6b69b32))
* **occt:** bump submodule to V8.0.1 ([#246](https://github.com/andymai/occt-wasm/issues/246)) ([e774ad0](https://github.com/andymai/occt-wasm/commit/e774ad004532688077fea75d10214ef83c2ca1f5)), closes [#243](https://github.com/andymai/occt-wasm/issues/243)

## [3.8.2](https://github.com/andymai/occt-wasm/compare/v3.8.1...v3.8.2) (2026-07-31)


### Bug Fixes

* **deps:** bump fast-uri and brace-expansion past their advisories ([#237](https://github.com/andymai/occt-wasm/issues/237)) ([75ccd35](https://github.com/andymai/occt-wasm/commit/75ccd351a4b892c647f2104b9c63e3ffd40c24a1))

## [3.8.1](https://github.com/andymai/occt-wasm/compare/v3.8.0...v3.8.1) (2026-07-28)


### Bug Fixes

* **ts:** decode wasm exceptions and repair the quick start example ([#224](https://github.com/andymai/occt-wasm/issues/224)) ([4fd0cdf](https://github.com/andymai/occt-wasm/commit/4fd0cdff4b919d3db328435fe63eb2f1c9770888))

## [3.8.0](https://github.com/andymai/occt-wasm/compare/v3.7.1...v3.8.0) (2026-07-20)


### Features

* **facade:** add reverseSurfaceU for indirect surface sketching ([#217](https://github.com/andymai/occt-wasm/issues/217)) ([6042241](https://github.com/andymai/occt-wasm/commit/6042241a40557ea07a1929a49d760e46a923ba34))

## [3.7.1](https://github.com/andymai/occt-wasm/compare/v3.7.0...v3.7.1) (2026-07-16)


### Performance

* **occt:** carry GeomLib_CheckCurveOnSurface flat-deviation fast path + gridfinity benchmarks ([#215](https://github.com/andymai/occt-wasm/issues/215)) ([c0b2ca6](https://github.com/andymai/occt-wasm/commit/c0b2ca61743bbe8bd6f5bd500fc1cd2011517ccf))

## [3.7.0](https://github.com/andymai/occt-wasm/compare/v3.6.2...v3.7.0) (2026-07-13)


### Features

* **facade:** arena memory-management primitives ([#205](https://github.com/andymai/occt-wasm/issues/205), [#206](https://github.com/andymai/occt-wasm/issues/206), [#207](https://github.com/andymai/occt-wasm/issues/207)) ([3da88bc](https://github.com/andymai/occt-wasm/commit/3da88bc00c3bdc25a2e59324b75357c26d47ea31))

## [3.6.2](https://github.com/andymai/occt-wasm/compare/v3.6.1...v3.6.2) (2026-07-11)


### Bug Fixes

* **deps:** bump crossbeam-epoch to 0.9.20 for RUSTSEC-2026-0204 ([#203](https://github.com/andymai/occt-wasm/issues/203)) ([7eaad21](https://github.com/andymai/occt-wasm/commit/7eaad21fcb4c5429df08773b5f127385e8ef5059))

## [3.6.1](https://github.com/andymai/occt-wasm/compare/v3.6.0...v3.6.1) (2026-06-26)


### Bug Fixes

* **facade:** preserve cone surfaces and boolean-cut colors in XCAF STEP export ([#195](https://github.com/andymai/occt-wasm/issues/195)) ([af54aed](https://github.com/andymai/occt-wasm/commit/af54aed2e139fa4d09252b5566211a540300478a))

## [3.6.0](https://github.com/andymai/occt-wasm/compare/v3.5.1...v3.6.0) (2026-06-24)


### Features

* **facade:** add located() cheap location-only move ([#188](https://github.com/andymai/occt-wasm/issues/188)) ([5efe7c4](https://github.com/andymai/occt-wasm/commit/5efe7c44750089e30939d4bfe4f07529ac7a1fcb))

## [3.5.1](https://github.com/andymai/occt-wasm/compare/v3.5.0...v3.5.1) (2026-06-23)


### Bug Fixes

* **occt:** document and release OCCT V8.0.0.p1 upstream fixes ([#184](https://github.com/andymai/occt-wasm/issues/184)) ([ea061f7](https://github.com/andymai/occt-wasm/commit/ea061f7c3cc6851cc63623a27715f0fda04b98f7))

## [3.5.0](https://github.com/andymai/occt-wasm/compare/v3.4.0...v3.5.0) (2026-06-18)


### Features

* **ts:** support Firefox 121+ ([#178](https://github.com/andymai/occt-wasm/issues/178)) ([50b5681](https://github.com/andymai/occt-wasm/commit/50b5681f55953c3acbb5b655a30f73d44b8ab5b9))


### Performance

* **facade:** single-pass buildMeshData tessellation ([#176](https://github.com/andymai/occt-wasm/issues/176)) ([ccee48d](https://github.com/andymai/occt-wasm/commit/ccee48d8eba51adff6fe987ae864e3b594f25433))

## [3.4.0](https://github.com/andymai/occt-wasm/compare/v3.3.2...v3.4.0) (2026-06-16)


### Features

* **facade:** expose NURBS curve edit/construct + Bezier pole read ([#173](https://github.com/andymai/occt-wasm/issues/173)) ([bd78b64](https://github.com/andymai/occt-wasm/commit/bd78b6414e854750a9dd0873e058a0240cda4207))

## [3.3.2](https://github.com/andymai/occt-wasm/compare/v3.3.1...v3.3.2) (2026-06-14)


### Bug Fixes

* **bench:** make the regression gate read results from a file ([#166](https://github.com/andymai/occt-wasm/issues/166)) ([9f53a82](https://github.com/andymai/occt-wasm/commit/9f53a824b7018cffe8e8f234c7054a6ede163ca7))
* **facade:** guard meshBatch allocations and drop dead sweep branch ([#165](https://github.com/andymai/occt-wasm/issues/165)) ([440e6dd](https://github.com/andymai/occt-wasm/commit/440e6dda83e85287b941dbda102edd13bab24fe2))
* **ts:** correct worker proxy signatures for offset and loft ([#158](https://github.com/andymai/occt-wasm/issues/158)) ([0162226](https://github.com/andymai/occt-wasm/commit/0162226ecebdf7f52ff18fe12a44b9963e656e09))
* **ts:** validate closed-union enums from the kernel instead of blind casts ([#164](https://github.com/andymai/occt-wasm/issues/164)) ([c09e546](https://github.com/andymai/occt-wasm/commit/c09e546985425db35522f0f066f6a5c38411ba94))

## [3.3.1](https://github.com/andymai/occt-wasm/compare/v3.3.0...v3.3.1) (2026-06-07)


### Bug Fixes

* **docker:** align standalone Dockerfile OCCT flags with builder image ([#149](https://github.com/andymai/occt-wasm/issues/149)) ([c4bb4dd](https://github.com/andymai/occt-wasm/commit/c4bb4ddb483cd0b04122b573b1fa3f638bb6ad8f))

## [3.3.0](https://github.com/andymai/occt-wasm/compare/v3.2.3...v3.3.0) (2026-06-07)


### Features

* inertia, point-in-solid, binary BREP, clamped B-splines, curve projection, relative meshing, aux-spine sweep, intersection cells ([#144](https://github.com/andymai/occt-wasm/issues/144)) ([94eee2a](https://github.com/andymai/occt-wasm/commit/94eee2a98b90416a62ac6ef76ae38ad61e753e3e))
* oriented sweep, half-space, and multiview SVG rendering ([#142](https://github.com/andymai/occt-wasm/issues/142)) ([a4f9dee](https://github.com/andymai/occt-wasm/commit/a4f9dee0f8220417397d6028c69a9d743b7e0493))


### Bug Fixes

* drop relaxed-SIMD so Safari/iOS can load the kernel ([#148](https://github.com/andymai/occt-wasm/issues/148)) ([b8dd52c](https://github.com/andymai/occt-wasm/commit/b8dd52c138fc741164dacf7ada23ce1815b8bcea))
* **facade:** normalize negative-volume solids in extrude ([#145](https://github.com/andymai/occt-wasm/issues/145)) ([27a4c45](https://github.com/andymai/occt-wasm/commit/27a4c45113bab5c64f0f87c7e9fd30e04afefc5a))

## [3.2.3](https://github.com/andymai/occt-wasm/compare/v3.2.2...v3.2.3) (2026-06-03)


### Bug Fixes

* **ts:** include README in the published npm package ([#140](https://github.com/andymai/occt-wasm/issues/140)) ([8b13312](https://github.com/andymai/occt-wasm/commit/8b13312db8fe27b819d3c1fb79b9e0278df258db))

## [3.2.2](https://github.com/andymai/occt-wasm/compare/v3.2.1...v3.2.2) (2026-06-03)


### Performance

* **facade:** skip per-vertex transform for identity-located faces ([#131](https://github.com/andymai/occt-wasm/issues/131)) ([adbb6c3](https://github.com/andymai/occt-wasm/commit/adbb6c3a9315d381d1c4a048f27e9ae483f33016))
* **ts:** bulk-marshal large arrays across the WASM boundary (~2.3x) ([#133](https://github.com/andymai/occt-wasm/issues/133)) ([33b644b](https://github.com/andymai/occt-wasm/commit/33b644b1b61d89bb9fa5d94abf55f68370a74f03))
* **ts:** bulk-marshal liftCurve2dToPlane points ([#135](https://github.com/andymai/occt-wasm/issues/135)) ([1f7f7d8](https://github.com/andymai/occt-wasm/commit/1f7f7d85437c22612e40d22c4ab20ac7ce434b96))
* **ts:** bulk-read large returned vectors across the WASM boundary ([#134](https://github.com/andymai/occt-wasm/issues/134)) ([9e216fa](https://github.com/andymai/occt-wasm/commit/9e216fa0bdd15eadbf94672e934af43094040786))

## [3.2.1](https://github.com/andymai/occt-wasm/compare/v3.2.0...v3.2.1) (2026-06-02)


### Bug Fixes

* **face:** orient glyph-counter holes via ShapeFix instead of unconditional reverse ([#128](https://github.com/andymai/occt-wasm/issues/128)) ([0792676](https://github.com/andymai/occt-wasm/commit/07926766281296e43d4ec7679950b7ab39c0dc72))

## [3.2.0](https://github.com/andymai/occt-wasm/compare/v3.1.1...v3.2.0) (2026-06-01)


### Features

* native parity fixes — helix length, compsolid subshape, mesh UVs ([#126](https://github.com/andymai/occt-wasm/issues/126)) ([b716a83](https://github.com/andymai/occt-wasm/commit/b716a834e9d936a523a9db8fff43b29205aea520))

## [3.1.1](https://github.com/andymai/occt-wasm/compare/v3.1.0...v3.1.1) (2026-05-29)


### Bug Fixes

* **occt:** bump OCCT submodule to V8.0.0 final ([#121](https://github.com/andymai/occt-wasm/issues/121)) ([c56e9b3](https://github.com/andymai/occt-wasm/commit/c56e9b3e5b0b6d7e484ce862a0687654a86d1dfb))

## [3.1.0](https://github.com/andymai/occt-wasm/compare/v3.0.0...v3.1.0) (2026-05-16)


### Features

* **crate:** publish occt-wasm to crates.io + add OIDC publish workflow ([#104](https://github.com/andymai/occt-wasm/issues/104)) ([8012869](https://github.com/andymai/occt-wasm/commit/8012869919436dbf622aea99f2fa57174421b48d))


### Bug Fixes

* **xtask:** rewrite WASI build path with emcc -sSTANDALONE_WASM ([#107](https://github.com/andymai/occt-wasm/issues/107)) ([f1c134d](https://github.com/andymai/occt-wasm/commit/f1c134d46159e33523895910bbbc052d7c6b48b5)), closes [#106](https://github.com/andymai/occt-wasm/issues/106)

## [3.0.0](https://github.com/andymai/occt-wasm/compare/v2.0.0...v3.0.0) (2026-05-05)


### ⚠ BREAKING CHANGES

* **facade:** close issue #90 parity gap — tolerance, AddOptimal bounds, shell sign ([#98](https://github.com/andymai/occt-wasm/issues/98))

### Features

* **facade:** close issue [#90](https://github.com/andymai/occt-wasm/issues/90) parity gap — tolerance, AddOptimal bounds, shell sign ([#98](https://github.com/andymai/occt-wasm/issues/98)) ([6fcf155](https://github.com/andymai/occt-wasm/commit/6fcf155bce52a2e0a97698fcc120b498c50e3f6e))

## [2.0.0](https://github.com/andymai/occt-wasm/compare/v1.7.1...v2.0.0) (2026-05-05)


### ⚠ BREAKING CHANGES

* **facade:** expose ruled, tolerance, surfaceCenterOfMass for issue #90 parity ([#94](https://github.com/andymai/occt-wasm/issues/94))

### Features

* **facade:** expose ruled, tolerance, surfaceCenterOfMass for issue [#90](https://github.com/andymai/occt-wasm/issues/90) parity ([#94](https://github.com/andymai/occt-wasm/issues/94)) ([7be8725](https://github.com/andymai/occt-wasm/commit/7be8725e6f87e2ed8bbdfe02b73060ba446ecca4))
* **ts:** expose raw module + kernel for third-party adapters ([#92](https://github.com/andymai/occt-wasm/issues/92)) ([98efd81](https://github.com/andymai/occt-wasm/commit/98efd8142936c7549440d0878f4f6f0024507709))

## [1.7.1](https://github.com/andymai/occt-wasm/compare/v1.7.0...v1.7.1) (2026-05-04)


### Bug Fixes

* **build:** docker crate copy + wasi_exports exclusion ([c7c3894](https://github.com/andymai/occt-wasm/commit/c7c3894b377bb104ea1840c869170ab6ed611d2d))

## [1.7.0](https://github.com/andymai/occt-wasm/compare/v1.6.0...v1.7.0) (2026-04-21)


### Features

* **facade:** add getFaceCylinderData for cylinder radius + direct flag ([#85](https://github.com/andymai/occt-wasm/issues/85)) ([41a0574](https://github.com/andymai/occt-wasm/commit/41a05740f45bc4436a68caa7b2c9e812ca57204b))

## [1.6.0](https://github.com/andymai/occt-wasm/compare/v1.5.0...v1.6.0) (2026-04-11)


### Features

* **crate:** add Rust crate for OCCT via wasmtime ([#82](https://github.com/andymai/occt-wasm/issues/82)) ([2775322](https://github.com/andymai/occt-wasm/commit/2775322ed33b5b8991b739556a44a4b491e68b60))

## [1.5.0](https://github.com/andymai/occt-wasm/compare/v1.4.0...v1.5.0) (2026-03-30)


### Features

* **ts:** batch APIs, STEP caching, and meshBatch optimization ([#76](https://github.com/andymai/occt-wasm/issues/76)) ([1be6e1f](https://github.com/andymai/occt-wasm/commit/1be6e1f9da6a7529f4bc9b44b0a7e2f0355ba7bb))

## [1.4.0](https://github.com/andymai/occt-wasm/compare/v1.3.0...v1.4.0) (2026-03-30)


### Features

* **ts:** unified init options + Comlink-based Web Worker support ([#72](https://github.com/andymai/occt-wasm/issues/72)) ([a15641a](https://github.com/andymai/occt-wasm/commit/a15641ad03504266222c8fb61d2686a9d35cbb81))

## [1.3.0](https://github.com/andymai/occt-wasm/compare/v1.2.2...v1.3.0) (2026-03-29)


### Features

* **ts:** structured error codes, named enums, and DX improvements ([#70](https://github.com/andymai/occt-wasm/issues/70)) ([37db183](https://github.com/andymai/occt-wasm/commit/37db183a98e3a3ec597e3f174c64acd514ae30fe))


### Bug Fixes

* **package:** add deep path exports for Emscripten module and WASM binary ([#69](https://github.com/andymai/occt-wasm/issues/69)) ([5591246](https://github.com/andymai/occt-wasm/commit/5591246c3e22ff951f8c89c77e0a81127b65b9c2))

## [1.2.2](https://github.com/andymai/occt-wasm/compare/v1.2.1...v1.2.2) (2026-03-29)


### Bug Fixes

* **package:** add deep path exports for Emscripten module and WASM binary ([#67](https://github.com/andymai/occt-wasm/issues/67)) ([4c1109c](https://github.com/andymai/occt-wasm/commit/4c1109c5adb6767f709c7662cbfe98a6f92e242e))

## [1.2.1](https://github.com/andymai/occt-wasm/compare/v1.2.0...v1.2.1) (2026-03-29)


### Bug Fixes

* **codegen:** robust embind close + missing makeNullShape + untracked file check ([#63](https://github.com/andymai/occt-wasm/issues/63)) ([a660e2e](https://github.com/andymai/occt-wasm/commit/a660e2e7b67cd3f732384678993c9c932ac27569))
* **facade:** draftPrism now applies taper angle ([#66](https://github.com/andymai/occt-wasm/issues/66)) ([a503c3a](https://github.com/andymai/occt-wasm/commit/a503c3a032f9ffb670b94a0c5ec68710b288cb13))

## [1.2.0](https://github.com/andymai/occt-wasm/compare/v1.1.0...v1.2.0) (2026-03-29)


### Features

* **codegen:** 100% facade methods generated (164/164) ([#60](https://github.com/andymai/occt-wasm/issues/60)) ([489437c](https://github.com/andymai/occt-wasm/commit/489437c2d22c4b3433c3bbb3a2d29a048e18a910))
* **codegen:** auto-generate bindings.cpp + CI drift check ([#62](https://github.com/andymai/occt-wasm/issues/62)) ([b0d2c7c](https://github.com/andymai/occt-wasm/commit/b0d2c7c725fccbfe2544565ec5678dfdccba5570))

## [1.1.0](https://github.com/andymai/occt-wasm/compare/v1.0.2...v1.1.0) (2026-03-28)


### Features

* **codegen:** migrate construction + topology + query + curve (66 methods) ([#58](https://github.com/andymai/occt-wasm/issues/58)) ([b1e8a9a](https://github.com/andymai/occt-wasm/commit/b1e8a9addf0245fcd3e8b98886a9affbfafbe4e7))
* **codegen:** migrate healing — first fully generated category ([#56](https://github.com/andymai/occt-wasm/issues/56)) ([8ec614f](https://github.com/andymai/occt-wasm/commit/8ec614fd785c85164235e9c556cfa281e5f3632c))

## [1.0.2](https://github.com/andymai/occt-wasm/compare/v1.0.1...v1.0.2) (2026-03-28)


### Bug Fixes

* **ci:** add registry-url and NODE_AUTH_TOKEN for npm publish ([772f7cc](https://github.com/andymai/occt-wasm/commit/772f7ccf0ac9cced4924b5601895992a8dd371e3))

## [1.0.1](https://github.com/andymai/occt-wasm/compare/v1.0.0...v1.0.1) (2026-03-28)


### Bug Fixes

* **ci:** remove registry-url from publish (let OIDC handle auth natively) ([72edb0d](https://github.com/andymai/occt-wasm/commit/72edb0dc94f43936050d010740289f544704e3a7))

## [0.1.10](https://github.com/andymai/occt-wasm/compare/v0.1.9...v0.1.10) (2026-03-28)


### Bug Fixes

* **ci:** overhaul CI/CD — caching, npm publish, perf ([#51](https://github.com/andymai/occt-wasm/issues/51)) ([c60eeb2](https://github.com/andymai/occt-wasm/commit/c60eeb2b16f78657a33b6419bc3dc1ff94fe9915))

## [0.1.9](https://github.com/andymai/occt-wasm/compare/v0.1.8...v0.1.9) (2026-03-28)


### Features

* **ts:** v1.0 prep — full TS wrapper, API audit, tests, docs, codegen ([#48](https://github.com/andymai/occt-wasm/issues/48)) ([8577f12](https://github.com/andymai/occt-wasm/commit/8577f126e3278c73c02ad48bc4f194918106ef63))


### Bug Fixes

* **docs:** correct README inconsistencies with actual source ([#46](https://github.com/andymai/occt-wasm/issues/46)) ([980567f](https://github.com/andymai/occt-wasm/commit/980567fa1a7803b31290ab6f93bca6dc32c16157))

## [0.1.8](https://github.com/andymai/occt-wasm/compare/v0.1.7...v0.1.8) (2026-03-28)


### Features

* **ci:** add benchmark baseline and regression gate ([#44](https://github.com/andymai/occt-wasm/issues/44)) ([9dbb531](https://github.com/andymai/occt-wasm/commit/9dbb531d2b086d9f8f9166074159257fc989bac3))

## [0.1.7](https://github.com/andymai/occt-wasm/compare/v0.1.6...v0.1.7) (2026-03-28)


### Features

* **codegen:** add SetupShape pattern, generate transforms ([#40](https://github.com/andymai/occt-wasm/issues/40)) ([8d966f3](https://github.com/andymai/occt-wasm/commit/8d966f37b59f7b94f091315ad2389e98a016a6f2))
* **docker:** full build pipeline with optimal layer caching ([#36](https://github.com/andymai/occt-wasm/issues/36)) ([c7322a8](https://github.com/andymai/occt-wasm/commit/c7322a897abc56ebc587092fe673b25e1e681503))
* **facade:** add importStl for STL file import ([#41](https://github.com/andymai/occt-wasm/issues/41)) ([ff31112](https://github.com/andymai/occt-wasm/commit/ff311125983b89baef36c11970849ccb5fafd4e5))
* **facade:** add meshBatch and CI benchmark tooling ([#43](https://github.com/andymai/occt-wasm/issues/43)) ([244ec0e](https://github.com/andymai/occt-wasm/commit/244ec0e4bc3250c8c97dffa5d492ba2258ca5bde))
* **facade:** integrate codegen output into build pipeline ([#38](https://github.com/andymai/occt-wasm/issues/38)) ([8ecce04](https://github.com/andymai/occt-wasm/commit/8ecce043eee6d3c72678295d31c57a4fcbaf0f7f))
* **perf:** SIMD, -O3, batch methods, and benchmark suite ([#42](https://github.com/andymai/occt-wasm/issues/42)) ([4fe229e](https://github.com/andymai/occt-wasm/commit/4fe229ef84d6fdda4dec52df80441a0be75bcc7a))
* **ts:** add FinalizationRegistry safety net for leaked kernels ([#33](https://github.com/andymai/occt-wasm/issues/33)) ([cde2654](https://github.com/andymai/occt-wasm/commit/cde2654baf8b58cf6de28000590f657086a94d81))
* **xtask:** auto-run codegen when generated facade is missing ([#39](https://github.com/andymai/occt-wasm/issues/39)) ([7d0cb3f](https://github.com/andymai/occt-wasm/commit/7d0cb3f93490626034cc74d5f664663af0d9e440))
* **xtask:** facade code generator v0.1.1 ([#37](https://github.com/andymai/occt-wasm/issues/37)) ([7bee33a](https://github.com/andymai/occt-wasm/commit/7bee33a8764f335f57929167b4150f332abedf79))

## [0.1.6](https://github.com/andymai/occt-wasm/compare/v0.1.5...v0.1.6) (2026-03-27)


### Features

* **ci:** switch to local publishing, simplify release workflow ([b23821c](https://github.com/andymai/occt-wasm/commit/b23821c9be4e0018099ec6a1b643604b5343b5ae))
* v0.2 WASM size optimization — drop IGES, filter unused libs ([7dade20](https://github.com/andymai/occt-wasm/commit/7dade20c6754273b7353480e1c9719792c8599f0))

## [0.1.5](https://github.com/andymai/occt-wasm/compare/v0.1.4...v0.1.5) (2026-03-27)


### Bug Fixes

* **xtask:** find wasm-opt via EMSDK env var in CI ([e572bf1](https://github.com/andymai/occt-wasm/commit/e572bf160f95f3dc32dba0cf4e5ce95346ca0002))

## [0.1.4](https://github.com/andymai/occt-wasm/compare/v0.1.3...v0.1.4) (2026-03-27)


### Features

* **ci:** add WASM build + test job with OCCT caching ([0e80e5e](https://github.com/andymai/occt-wasm/commit/0e80e5e2626aa6064bc79c7705f7a2460bfacb3c))
* **ci:** cache OCCT static libs across CI runs ([720c34d](https://github.com/andymai/occt-wasm/commit/720c34d20b658cf24065ab992fe4e4628fb89aeb))


### Bug Fixes

* **ci:** patch RapidJSON const-member assignment bug in CI ([b278fe7](https://github.com/andymai/occt-wasm/commit/b278fe7a3f8325834c70bd6213d3ec5c8fec0933))

## [0.1.3](https://github.com/andymai/occt-wasm/compare/v0.1.2...v0.1.3) (2026-03-27)


### Features

* **docs:** add Three.js browser example ([#12](https://github.com/andymai/occt-wasm/issues/12)) ([50d9f05](https://github.com/andymai/occt-wasm/commit/50d9f056dc458efcee1547da916c4bc90389ff7f))
* **facade:** add ascii flag to exportStl ([51ec698](https://github.com/andymai/occt-wasm/commit/51ec698c4cfa85c589e5c15a19c0d8152f0ef7a5))
* **facade:** add bsplineSurface for grid-to-surface construction ([55df233](https://github.com/andymai/occt-wasm/commit/55df233b8396ae0d740a28aa6817068773d6bde0))
* **facade:** add buildCurves3d and fixWireOnFace ([e297a7f](https://github.com/andymai/occt-wasm/commit/e297a7f72cbc20462c9aa3c3c023d5b62754502b))
* **facade:** add edge groups to wireframe data ([#23](https://github.com/andymai/occt-wasm/issues/23)) ([74aa357](https://github.com/andymai/occt-wasm/commit/74aa3576d1dff09c2162ce53b1b640a9c1efe837))
* **facade:** add face groups to mesh + export HEAP32 ([#22](https://github.com/andymai/occt-wasm/issues/22)) ([2a3d33c](https://github.com/andymai/occt-wasm/commit/2a3d33c902a07d38ec747acac3bf0426073632f7))
* **facade:** add IGES I/O, iterShapes, edgeToFaceMap — 148 methods ([#20](https://github.com/andymai/occt-wasm/issues/20)) ([c32174d](https://github.com/andymai/occt-wasm/commit/c32174d2e893c586b039ff122dfcf0707f852380))
* **facade:** add loftWithVertices (BRepOffsetAPI_ThruSections::AddVertex) ([6308027](https://github.com/andymai/occt-wasm/commit/63080276288b27dbffdebafd1b5498c4d01909d6))
* **facade:** add makeFaceOnSurface (face from surface + wire) ([b331635](https://github.com/andymai/occt-wasm/commit/b3316354208252f088fce9c42d6d8251c64a48af))
* **facade:** add makeTangentArc (GC_MakeArcOfCircle with tangent) ([8555942](https://github.com/andymai/occt-wasm/commit/85559421ffc4c99ace558b476f1d3037894bffb8))
* **facade:** add projectEdges, getNurbsCurveData, liftCurve2dToPlane ([9f3214e](https://github.com/andymai/occt-wasm/commit/9f3214e8d0387559abedccb0eab4740b7d1c16d4))
* **facade:** add XCAF document support (createXCAFDocument, writeXCAFToSTEP) ([4d8d831](https://github.com/andymai/occt-wasm/commit/4d8d8318ec0e9955d7dc992efe2ff2ccd85037b1))
* **facade:** expand to 40 methods — modeling, sweeps, construction, transforms ([#7](https://github.com/andymai/occt-wasm/issues/7)) ([8048576](https://github.com/andymai/occt-wasm/commit/8048576edec235acad8bec5d54365b2023aaa18d))
* **facade:** fix thicken for faces, add makeNullShape, export exception helpers ([ae95c89](https://github.com/andymai/occt-wasm/commit/ae95c89707486629487e95d5a9d7603bac86ed21))
* **facade:** hand-written C++ facade with arena-based API ([#3](https://github.com/andymai/occt-wasm/issues/3)) ([98d50c4](https://github.com/andymai/occt-wasm/commit/98d50c426b5b5ddf96beb6d27069094ff6754fc2))
* **facade:** massive expansion to 142 methods (75% coverage) ([#19](https://github.com/andymai/occt-wasm/issues/19)) ([3020d07](https://github.com/andymai/occt-wasm/commit/3020d07971f0d758d30d3112d10176b9018fd968))
* **facade:** Phase 1 — core gaps for brepjs KernelAdapter ([#14](https://github.com/andymai/occt-wasm/issues/14)) ([ef79391](https://github.com/andymai/occt-wasm/commit/ef79391398cd1a2a5c9e57767b0e9d0fdd163b17))
* **facade:** phase 2 — builder + topology expansion ([#15](https://github.com/andymai/occt-wasm/issues/15)) ([9bf19b4](https://github.com/andymai/occt-wasm/commit/9bf19b457771560b3bd7f1233fbb1816c4b202ab))
* **facade:** phase 3 — sweep, modifier, transform expansion ([#16](https://github.com/andymai/occt-wasm/issues/16)) ([8246ad4](https://github.com/andymai/occt-wasm/commit/8246ad4f0992e362180dff545e5ae7b305a43d1e))
* **facade:** phase 4 — evolution tracking (shape history) ([#17](https://github.com/andymai/occt-wasm/issues/17)) ([b818eb2](https://github.com/andymai/occt-wasm/commit/b818eb2af9a0d7537da4afa5fdfe430f673f5b54))
* **facade:** phase 5 — remaining evolution + curve ops ([#18](https://github.com/andymai/occt-wasm/issues/18)) ([5a3ec07](https://github.com/andymai/occt-wasm/commit/5a3ec078a43d1972ae665e4d73a9306b7a9022ec))
* **facade:** return full curvature data (mean, gaussian, max, min) ([c173e8c](https://github.com/andymai/occt-wasm/commit/c173e8c6b585ef7b0b47358767a69e9366d58ce4))
* initial repo scaffold ([3271923](https://github.com/andymai/occt-wasm/commit/32719238a843e836a60697d0bf7977c8504fb012))
* npm publish pipeline with OIDC trusted publishing ([#25](https://github.com/andymai/occt-wasm/issues/25)) ([f292d64](https://github.com/andymai/occt-wasm/commit/f292d6422cb00ef679fe41dd15b2c830cf2d2e96))
* **ts:** implement OcctKernel TypeScript wrapper ([#6](https://github.com/andymai/occt-wasm/issues/6)) ([2fbe646](https://github.com/andymai/occt-wasm/commit/2fbe646ba780f28a2c4431a6c8838a95aab9771b))
* **ts:** update wrapper + add 21 tests for expanded facade ([#8](https://github.com/andymai/occt-wasm/issues/8)) ([375412a](https://github.com/andymai/occt-wasm/commit/375412ad50b1e5b1364abb1c0eb0ef47f3b7fddc))
* XCAF document API with assembly, color, and glTF export ([#24](https://github.com/andymai/occt-wasm/issues/24)) ([2b19c15](https://github.com/andymai/occt-wasm/commit/2b19c1549a8b5b0e018bcb53c248a9b81563ada7))
* **xtask:** implement full build pipeline ([#4](https://github.com/andymai/occt-wasm/issues/4)) ([5636d27](https://github.com/andymai/occt-wasm/commit/5636d277bda5df22aac1d64930f841128ff4da1f))


### Bug Fixes

* **ci:** fetch RapidJSON headers in release workflow ([9a8ac25](https://github.com/andymai/occt-wasm/commit/9a8ac253a9fa15722b2c894b14fd01ab17e55999))
* **ci:** include .github in release-please commit tracking ([2728d41](https://github.com/andymai/occt-wasm/commit/2728d41d79909c36de545de84296d17fbc01f306))
* **ci:** use correct dtolnay/rust-toolchain action syntax ([#11](https://github.com/andymai/occt-wasm/issues/11)) ([97e61f2](https://github.com/andymai/occt-wasm/commit/97e61f2b5a40e4c8f9b13f452300d9fdcf88adfb))
* **facade:** add ShapeFix fallback for makeWire gap closing ([d7327cb](https://github.com/andymai/occt-wasm/commit/d7327cb224684df3d59f1cc16cd10318531f6a85))
* **facade:** curveIsClosed handles wires via BRep_Tool::IsClosed ([3e73a82](https://github.com/andymai/occt-wasm/commit/3e73a8209dee7211e5de71fb1b8cc23a5a4d4f18))
* **facade:** deduplicate getSubShapes using IndexedMap ([#21](https://github.com/andymai/occt-wasm/issues/21)) ([aa1c780](https://github.com/andymai/occt-wasm/commit/aa1c780ab3fcb97c6c2c84bd9294d8e62a8ea4e4))
* **facade:** deduplicate wireframe edges + add edge hash ([9ebf199](https://github.com/andymai/occt-wasm/commit/9ebf199b26b7a691c8a0ea88c54da2c4a3f6b812))
* **facade:** fix makeCone argument order (R1, R2, H not R1, H, R2) ([07dea3d](https://github.com/andymai/occt-wasm/commit/07dea3d3e40a142ea0daf369783ed95cb7f97b1b))
* **facade:** makeSolid handles compounds and solids gracefully ([f815b75](https://github.com/andymai/occt-wasm/commit/f815b75752cf2643cc73067a06b4b5a966bdfc62))
* **facade:** surfaceNormal respects face orientation (flip for REVERSED) ([6be2bfe](https://github.com/andymai/occt-wasm/commit/6be2bfe743dc7da2ce3544d4698523fb768795ce))
* **facade:** thickenWithHistory face/shell fix, revert getSubShapes ([1b760eb](https://github.com/andymai/occt-wasm/commit/1b760ebbddb500e116fd3045d100a07fa2512e31))
* **facade:** thickenWithHistory uses BRepOffset_MakeOffset for faces ([89e7b11](https://github.com/andymai/occt-wasm/commit/89e7b11ba945645795e3790285d3b9d05c387996))
* **facade:** wire-aware curveParameters, curvePointAtParam, curveTangent ([ec94c9c](https://github.com/andymai/occt-wasm/commit/ec94c9ce8960fa3a673a30a601b90ad1e712e95f))
* **facade:** wire-aware curveType, curveLength, curveIsPeriodic ([1618fea](https://github.com/andymai/occt-wasm/commit/1618fea11b28b4b9719a5080667642a28e34e850))

## [0.1.2](https://github.com/andymai/occt-wasm/compare/v0.1.1...v0.1.2) (2026-03-27)


### Features

* **docs:** add Three.js browser example ([#12](https://github.com/andymai/occt-wasm/issues/12)) ([50d9f05](https://github.com/andymai/occt-wasm/commit/50d9f056dc458efcee1547da916c4bc90389ff7f))
* **facade:** add ascii flag to exportStl ([51ec698](https://github.com/andymai/occt-wasm/commit/51ec698c4cfa85c589e5c15a19c0d8152f0ef7a5))
* **facade:** add bsplineSurface for grid-to-surface construction ([55df233](https://github.com/andymai/occt-wasm/commit/55df233b8396ae0d740a28aa6817068773d6bde0))
* **facade:** add buildCurves3d and fixWireOnFace ([e297a7f](https://github.com/andymai/occt-wasm/commit/e297a7f72cbc20462c9aa3c3c023d5b62754502b))
* **facade:** add edge groups to wireframe data ([#23](https://github.com/andymai/occt-wasm/issues/23)) ([74aa357](https://github.com/andymai/occt-wasm/commit/74aa3576d1dff09c2162ce53b1b640a9c1efe837))
* **facade:** add face groups to mesh + export HEAP32 ([#22](https://github.com/andymai/occt-wasm/issues/22)) ([2a3d33c](https://github.com/andymai/occt-wasm/commit/2a3d33c902a07d38ec747acac3bf0426073632f7))
* **facade:** add IGES I/O, iterShapes, edgeToFaceMap — 148 methods ([#20](https://github.com/andymai/occt-wasm/issues/20)) ([c32174d](https://github.com/andymai/occt-wasm/commit/c32174d2e893c586b039ff122dfcf0707f852380))
* **facade:** add loftWithVertices (BRepOffsetAPI_ThruSections::AddVertex) ([6308027](https://github.com/andymai/occt-wasm/commit/63080276288b27dbffdebafd1b5498c4d01909d6))
* **facade:** add makeFaceOnSurface (face from surface + wire) ([b331635](https://github.com/andymai/occt-wasm/commit/b3316354208252f088fce9c42d6d8251c64a48af))
* **facade:** add makeTangentArc (GC_MakeArcOfCircle with tangent) ([8555942](https://github.com/andymai/occt-wasm/commit/85559421ffc4c99ace558b476f1d3037894bffb8))
* **facade:** add projectEdges, getNurbsCurveData, liftCurve2dToPlane ([9f3214e](https://github.com/andymai/occt-wasm/commit/9f3214e8d0387559abedccb0eab4740b7d1c16d4))
* **facade:** add XCAF document support (createXCAFDocument, writeXCAFToSTEP) ([4d8d831](https://github.com/andymai/occt-wasm/commit/4d8d8318ec0e9955d7dc992efe2ff2ccd85037b1))
* **facade:** expand to 40 methods — modeling, sweeps, construction, transforms ([#7](https://github.com/andymai/occt-wasm/issues/7)) ([8048576](https://github.com/andymai/occt-wasm/commit/8048576edec235acad8bec5d54365b2023aaa18d))
* **facade:** fix thicken for faces, add makeNullShape, export exception helpers ([ae95c89](https://github.com/andymai/occt-wasm/commit/ae95c89707486629487e95d5a9d7603bac86ed21))
* **facade:** hand-written C++ facade with arena-based API ([#3](https://github.com/andymai/occt-wasm/issues/3)) ([98d50c4](https://github.com/andymai/occt-wasm/commit/98d50c426b5b5ddf96beb6d27069094ff6754fc2))
* **facade:** massive expansion to 142 methods (75% coverage) ([#19](https://github.com/andymai/occt-wasm/issues/19)) ([3020d07](https://github.com/andymai/occt-wasm/commit/3020d07971f0d758d30d3112d10176b9018fd968))
* **facade:** Phase 1 — core gaps for brepjs KernelAdapter ([#14](https://github.com/andymai/occt-wasm/issues/14)) ([ef79391](https://github.com/andymai/occt-wasm/commit/ef79391398cd1a2a5c9e57767b0e9d0fdd163b17))
* **facade:** phase 2 — builder + topology expansion ([#15](https://github.com/andymai/occt-wasm/issues/15)) ([9bf19b4](https://github.com/andymai/occt-wasm/commit/9bf19b457771560b3bd7f1233fbb1816c4b202ab))
* **facade:** phase 3 — sweep, modifier, transform expansion ([#16](https://github.com/andymai/occt-wasm/issues/16)) ([8246ad4](https://github.com/andymai/occt-wasm/commit/8246ad4f0992e362180dff545e5ae7b305a43d1e))
* **facade:** phase 4 — evolution tracking (shape history) ([#17](https://github.com/andymai/occt-wasm/issues/17)) ([b818eb2](https://github.com/andymai/occt-wasm/commit/b818eb2af9a0d7537da4afa5fdfe430f673f5b54))
* **facade:** phase 5 — remaining evolution + curve ops ([#18](https://github.com/andymai/occt-wasm/issues/18)) ([5a3ec07](https://github.com/andymai/occt-wasm/commit/5a3ec078a43d1972ae665e4d73a9306b7a9022ec))
* **facade:** return full curvature data (mean, gaussian, max, min) ([c173e8c](https://github.com/andymai/occt-wasm/commit/c173e8c6b585ef7b0b47358767a69e9366d58ce4))
* initial repo scaffold ([3271923](https://github.com/andymai/occt-wasm/commit/32719238a843e836a60697d0bf7977c8504fb012))
* npm publish pipeline with OIDC trusted publishing ([#25](https://github.com/andymai/occt-wasm/issues/25)) ([f292d64](https://github.com/andymai/occt-wasm/commit/f292d6422cb00ef679fe41dd15b2c830cf2d2e96))
* **ts:** implement OcctKernel TypeScript wrapper ([#6](https://github.com/andymai/occt-wasm/issues/6)) ([2fbe646](https://github.com/andymai/occt-wasm/commit/2fbe646ba780f28a2c4431a6c8838a95aab9771b))
* **ts:** update wrapper + add 21 tests for expanded facade ([#8](https://github.com/andymai/occt-wasm/issues/8)) ([375412a](https://github.com/andymai/occt-wasm/commit/375412ad50b1e5b1364abb1c0eb0ef47f3b7fddc))
* XCAF document API with assembly, color, and glTF export ([#24](https://github.com/andymai/occt-wasm/issues/24)) ([2b19c15](https://github.com/andymai/occt-wasm/commit/2b19c1549a8b5b0e018bcb53c248a9b81563ada7))
* **xtask:** implement full build pipeline ([#4](https://github.com/andymai/occt-wasm/issues/4)) ([5636d27](https://github.com/andymai/occt-wasm/commit/5636d277bda5df22aac1d64930f841128ff4da1f))


### Bug Fixes

* **ci:** use correct dtolnay/rust-toolchain action syntax ([#11](https://github.com/andymai/occt-wasm/issues/11)) ([97e61f2](https://github.com/andymai/occt-wasm/commit/97e61f2b5a40e4c8f9b13f452300d9fdcf88adfb))
* **facade:** add ShapeFix fallback for makeWire gap closing ([d7327cb](https://github.com/andymai/occt-wasm/commit/d7327cb224684df3d59f1cc16cd10318531f6a85))
* **facade:** curveIsClosed handles wires via BRep_Tool::IsClosed ([3e73a82](https://github.com/andymai/occt-wasm/commit/3e73a8209dee7211e5de71fb1b8cc23a5a4d4f18))
* **facade:** deduplicate getSubShapes using IndexedMap ([#21](https://github.com/andymai/occt-wasm/issues/21)) ([aa1c780](https://github.com/andymai/occt-wasm/commit/aa1c780ab3fcb97c6c2c84bd9294d8e62a8ea4e4))
* **facade:** deduplicate wireframe edges + add edge hash ([9ebf199](https://github.com/andymai/occt-wasm/commit/9ebf199b26b7a691c8a0ea88c54da2c4a3f6b812))
* **facade:** fix makeCone argument order (R1, R2, H not R1, H, R2) ([07dea3d](https://github.com/andymai/occt-wasm/commit/07dea3d3e40a142ea0daf369783ed95cb7f97b1b))
* **facade:** makeSolid handles compounds and solids gracefully ([f815b75](https://github.com/andymai/occt-wasm/commit/f815b75752cf2643cc73067a06b4b5a966bdfc62))
* **facade:** surfaceNormal respects face orientation (flip for REVERSED) ([6be2bfe](https://github.com/andymai/occt-wasm/commit/6be2bfe743dc7da2ce3544d4698523fb768795ce))
* **facade:** thickenWithHistory face/shell fix, revert getSubShapes ([1b760eb](https://github.com/andymai/occt-wasm/commit/1b760ebbddb500e116fd3045d100a07fa2512e31))
* **facade:** thickenWithHistory uses BRepOffset_MakeOffset for faces ([89e7b11](https://github.com/andymai/occt-wasm/commit/89e7b11ba945645795e3790285d3b9d05c387996))
* **facade:** wire-aware curveParameters, curvePointAtParam, curveTangent ([ec94c9c](https://github.com/andymai/occt-wasm/commit/ec94c9ce8960fa3a673a30a601b90ad1e712e95f))
* **facade:** wire-aware curveType, curveLength, curveIsPeriodic ([1618fea](https://github.com/andymai/occt-wasm/commit/1618fea11b28b4b9719a5080667642a28e34e850))

## [0.1.1](https://github.com/andymai/occt-wasm/compare/v0.1.0...v0.1.1) (2026-03-26)


### Features

* **facade:** expand to 40 methods — modeling, sweeps, construction, transforms ([#7](https://github.com/andymai/occt-wasm/issues/7)) ([8048576](https://github.com/andymai/occt-wasm/commit/8048576edec235acad8bec5d54365b2023aaa18d))
* **facade:** hand-written C++ facade with arena-based API ([#3](https://github.com/andymai/occt-wasm/issues/3)) ([98d50c4](https://github.com/andymai/occt-wasm/commit/98d50c426b5b5ddf96beb6d27069094ff6754fc2))
* initial repo scaffold ([3271923](https://github.com/andymai/occt-wasm/commit/32719238a843e836a60697d0bf7977c8504fb012))
* **ts:** implement OcctKernel TypeScript wrapper ([#6](https://github.com/andymai/occt-wasm/issues/6)) ([2fbe646](https://github.com/andymai/occt-wasm/commit/2fbe646ba780f28a2c4431a6c8838a95aab9771b))
* **ts:** update wrapper + add 21 tests for expanded facade ([#8](https://github.com/andymai/occt-wasm/issues/8)) ([375412a](https://github.com/andymai/occt-wasm/commit/375412ad50b1e5b1364abb1c0eb0ef47f3b7fddc))
* **xtask:** implement full build pipeline ([#4](https://github.com/andymai/occt-wasm/issues/4)) ([5636d27](https://github.com/andymai/occt-wasm/commit/5636d277bda5df22aac1d64930f841128ff4da1f))


### Bug Fixes

* **ci:** use correct dtolnay/rust-toolchain action syntax ([#11](https://github.com/andymai/occt-wasm/issues/11)) ([97e61f2](https://github.com/andymai/occt-wasm/commit/97e61f2b5a40e4c8f9b13f452300d9fdcf88adfb))
