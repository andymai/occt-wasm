/**
 * OCCT's pipe sweeps do not check what they are given, and a Release build has
 * none of OCCT's own guards. These inputs used to be WASM traps, and the two
 * limits corrupted memory so that every later kernel call failed.
 */
/* eslint-disable @typescript-eslint/no-explicit-any */
import { describe, it, expect, beforeAll, afterEach, afterAll } from "vitest";
import { resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = dirname(fileURLToPath(import.meta.url));

let kernel: any;
let SweepMode: any;
let SweepLaw: any;

beforeAll(async () => {
    const jsPath = resolve(__dirname, "../dist/occt-wasm.js");
    const wasmPath = resolve(__dirname, "../dist/occt-wasm.wasm");
    const createModule = (await import(jsPath)).default;
    const Module = await createModule({
        locateFile: (p: string) => (p.endsWith(".wasm") ? wasmPath : p),
    });
    const mod = await import(resolve(__dirname, "../ts/src/index.ts"));
    kernel = new (mod.OcctKernel as any)(Module);
    ({ SweepMode, SweepLaw } = mod);
}, 30_000);

afterEach(() => kernel.releaseAll());
afterAll(() => kernel[Symbol.dispose]());

const point = (x: number, y: number, z: number) => ({ x, y, z });
const circle = (radius = 2) => kernel.makeWire([kernel.makeCircleEdge(point(0, 0, 0), point(0, 0, 1), radius)]);
const line = (height = 20) => kernel.makeWire([kernel.makeLineEdge(point(0, 0, 0), point(0, 0, height))]);
const emptyWire = () => kernel.makeWire([]);
/** A sphere face's wire, whose edges at the poles are degenerate. */
const poleWire = () => kernel.getSubShapes(kernel.getSubShapes(kernel.makeSphere(5), "face")[0], "wire")[0];

type Inputs = { profile: number; spine: number; aux?: number };
const methods: [string, boolean, (inputs: Inputs) => unknown][] = [
    ["pipe", false, ({ profile, spine }) => kernel.pipe(profile, spine)],
    ["pipeWithHistory", false, ({ profile, spine }) => kernel.pipeWithHistory(profile, spine, [], 1000)],
    ["sweep", false, ({ profile, spine }) => kernel.sweep(profile, spine)],
    ["sweepPipeShell", false, ({ profile, spine }) => kernel.sweepPipeShell(profile, spine)],
    [
        "sweepOriented",
        true,
        ({ profile, spine, aux }) =>
            kernel.sweepOriented(profile, spine, aux === undefined ? SweepMode.Fixed : SweepMode.Auxiliary, undefined, aux),
    ],
    [
        "sweepAdvanced",
        true,
        ({ profile, spine, aux }) =>
            kernel.sweepAdvanced(profile, spine, aux === undefined ? {} : { mode: SweepMode.Auxiliary, auxSpine: aux }),
    ],
    [
        "sweepFull",
        true,
        ({ profile, spine, aux }) =>
            kernel.sweepFull(profile, spine, aux === undefined ? {} : { mode: SweepMode.Auxiliary, auxSpine: aux }),
    ],
    [
        "sweepWithHistory",
        true,
        ({ profile, spine, aux }) =>
            kernel.sweepWithHistory(
                profile,
                spine,
                [],
                1000,
                aux === undefined ? {} : { mode: SweepMode.Auxiliary, auxSpine: aux },
            ),
    ],
];

const badInputs: [string, RegExp, () => Inputs][] = [
    ["an empty wire as spine", /spine has no edge/, () => ({ profile: circle(), spine: emptyWire() })],
    // OCCT marks an edge this short as degenerate.
    ["a spine a nanometre long", /spine has (a degenerate edge|no length)/, () => ({ profile: circle(), spine: line(1e-9) })],
    ["a degenerate edge in the spine", /spine has a degenerate edge/, () => ({ profile: circle(), spine: poleWire() })],
    [
        "an edge as spine",
        /spine must be a wire/,
        () => ({ profile: circle(), spine: kernel.makeLineEdge(point(0, 0, 0), point(0, 0, 20)) }),
    ],
    ["a null spine", /spine must be a wire/, () => ({ profile: circle(), spine: kernel.makeNullShape() })],
    ["an empty wire as profile", /profile has no edge/, () => ({ profile: emptyWire(), spine: line() })],
    ["a degenerate edge in the profile", /profile has a degenerate edge/, () => ({ profile: poleWire(), spine: line() })],
    ["a null profile", /profile is null/, () => ({ profile: kernel.makeNullShape(), spine: line() })],
    [
        "a bare degenerate edge as profile",
        /profile has a degenerate edge/,
        () => ({ profile: kernel.getSubShapes(kernel.makeSphere(5), "edge")[0], spine: line() }),
    ],
    ["a profile too small to have a length", /profile has no length/, () => ({ profile: circle(1e-9), spine: line() })],
];
const badGuides: [string, RegExp, () => Inputs][] = [
    ["an empty wire as guide", /auxiliary spine has no edge/, () => ({ profile: circle(), spine: line(), aux: emptyWire() })],
    [
        "an edge as guide",
        /auxiliary spine must be a wire/,
        () => ({ profile: circle(), spine: line(), aux: kernel.makeLineEdge(point(5, 0, 0), point(5, 0, 20)) }),
    ],
];

const stillWorks = () => expect(kernel.getVolume(kernel.sweepFull(circle(1), line(4)))).toBeCloseTo(4 * Math.PI, 6);

describe.each(methods)("%s refuses what OCCT would crash on", (_method, takesGuide, call) => {
    it.each(takesGuide ? [...badInputs, ...badGuides] : badInputs)("%s", (_name, message, inputs) => {
        const given = inputs();
        expect(() => call(given)).toThrow(message);
        stillWorks();
    });

    it("still sweeps a circle along a line", () => {
        expect(() => call({ profile: circle(), spine: line() })).not.toThrow();
    });
});

describe("approximation limits that corrupted memory", () => {
    const scaled = { law: undefined as unknown, lawLength: 1, lawEndFactor: 0.5 };
    const square = () =>
        [
            [[-5, -5], [5, -5]],
            [[5, -5], [5, 5]],
            [[5, 5], [-5, 5]],
            [[-5, 5], [-5, -5]],
        ].map(([a, b]) => kernel.makeLineEdge(point(a![0]!, a![1]!, 0), point(b![0]!, b![1]!, 0)));

    it.each([
        ["sweepFull", (maxSegments: number) => kernel.sweepFull(circle(12), line(100), { ...scaled, law: SweepLaw.Linear, maxSegments })],
        [
            "sweepWithHistory",
            (maxSegments: number) =>
                kernel.sweepWithHistory(circle(12), line(100), [], 1000, { ...scaled, law: SweepLaw.Linear, maxSegments }),
        ],
    ])("%s bounds maxSegments", (_name, call) => {
        expect(() => call(1e9)).toThrow(/maxSegments must be at most 10000/);
        stillWorks();
        expect(() => call(10_000)).not.toThrow();
        stillWorks();
    });

    it.each([Number.NaN, 1e30, Number.POSITIVE_INFINITY])("fillSurface refuses a count of %s", (count) => {
        for (const field of ["degree", "pointsOnCurve", "iterations", "maxDegree", "maxSegments"]) {
            expect(() => kernel.fillSurface(square(), { [field]: count }), field).toThrow(/finite integers/);
        }
        stillWorks();
    });

    it("fillSurface bounds maxDegree at the highest degree a B-spline can have", () => {
        const fill = (maxDegree: number) => kernel.fillSurface(square(), { points: [point(0, 0, 3)], maxDegree });
        expect(() => fill(1e9)).toThrow(/maxDegree must be at most 25/);
        expect(() => fill(26)).toThrow(/maxDegree must be at most 25/);
        stillWorks();
        expect(() => fill(25)).not.toThrow();
        stillWorks();
    });
});
