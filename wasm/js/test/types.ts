// Checked by `tsc -p wasm/js` in strict mode (the gate). It is not run.
import { Settings, MachDesignError, ConfigError, init, vonMisesSafetyFactor, vonMisesStress, boltTorque,
  marinEnduranceLimit, hertzSphereContact, helicalSpringSolidLength, boltTorqueBatch,
  clampedMemberStiffness, type Uncertain, type Propagated } from "../index.js";

const plain: number = vonMisesStress(1, 2, 3, 4, 5, 6);
const named: number = vonMisesStress({ sigmaXx: 1, sigmaYy: 2, sigmaZz: 3, sigmaXy: 4, sigmaYz: 5, sigmaZx: 6 });
const safety: { safetyFactor: number; noLoad: boolean } =
  vonMisesSafetyFactor({ sigmaXx: 1, sigmaYy: 2, sigmaZz: 3, sigmaXy: 4, sigmaYz: 5, sigmaZx: 6, sy: 7 });
const u: Uncertain = boltTorque({ k: 0.2, d: 0.01, force: { value: 1e4, stdDev: 100 } });
const p: Propagated = boltTorque({ k: 0.2, d: 0.01, force: { value: 1e4, stdDev: 100 } }, { correlation: null });
const used: string[] = marinEnduranceLimit({ sePrime: 1, surface: 0.8 }).used;
const hertz = hertzSphereContact({ force: 1, e1: 1, nu1: 0.3, d1: null, e2: 1, nu2: 0.3, d2: 0.1 });
const solid: number = helicalSpringSolidLength("squared", 0.002, 10);
const batch = boltTorqueBatch({ k: [1], d: [1], force: [1] });
const first: number | undefined = batch.firstBad?.index;
const km: number = clampedMemberStiffness(0.01, 0.015, [[0.01, 2e11], { thickness: 0.01, modulus: 1e11 }]);
const settings: Settings = new Settings().set("a", 1).setNamed("b", "c");
const fp: bigint = settings.fingerprint();
const e = new MachDesignError(10, "x", "y");
const kind: string = e.kind;
const line: number = new ConfigError(35, null, null, 1, 0, 1).line;
// @ts-expect-error a text is not a number
vonMisesStress("1", 2, 3, 4, 5, 6);
// @ts-expect-error an unknown name
vonMisesStress({ sigmaXx: 1, wrong: 2 });
// @ts-expect-error only some calls accept an uncertain number
helicalSpringSolidLength({ value: 1, stdDev: 0 }, 1, 1);
void [plain, named, safety, u, p, used, hertz, solid, first, km, fp, kind, line, init];

// Default package initialization accepts no source.
import { load } from "../index.js";
void load();
