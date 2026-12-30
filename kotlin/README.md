<!-- user-page -->
# machdesign for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-machdesign/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-machdesign/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-machdesign/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-machdesign/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-machdesign/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-machdesign/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-machdesign/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-machdesign/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-machdesign/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-machdesign/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-machdesign/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-machdesign/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-machdesign/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-machdesign/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-machdesign/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-machdesign/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-machdesign/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-machdesign/blob/main/vb/README.md)

<!-- functions: start -->

| Function | Inputs | Result | Forms |
| --- | --- | --- | --- |
| `stressTransform2d` | sigmaX (Pa), sigmaY (Pa), tauXy (Pa), theta (rad) | sigmaX (Pa), sigmaY (Pa), tau (Pa) |  |
| `mohrCircle2d` | sigmaX (Pa), sigmaY (Pa), tauXy (Pa) | centre (Pa), radius (Pa), sigma1 (Pa), sigma2 (Pa), tauMax (Pa), thetaP (rad) |  |
| `stressInvariants3d` | sigmaXx (Pa), sigmaYy (Pa), sigmaZz (Pa), sigmaXy (Pa), sigmaYz (Pa), sigmaZx (Pa) | i1 (Pa), i2 (Pa2), i3 (Pa3) |  |
| `principalStresses3d` | sigmaXx (Pa), sigmaYy (Pa), sigmaZz (Pa), sigmaXy (Pa), sigmaYz (Pa), sigmaZx (Pa) | sigma1 (Pa), sigma2 (Pa), sigma3 (Pa) |  |
| `octahedralShearStress` | s1 (Pa), s2 (Pa), s3 (Pa) | tau (Pa) | `octahedralShearStressU`, `octahedralShearStressPropagate` |
| `vonMisesStress` | sigmaXx (Pa), sigmaYy (Pa), sigmaZz (Pa), sigmaXy (Pa), sigmaYz (Pa), sigmaZx (Pa) | sigma (Pa) | `vonMisesStressU`, `vonMisesStressPropagate` |
| `trescaStress` | s1 (Pa), s2 (Pa), s3 (Pa) | sigma (Pa) | `trescaStressU`, `trescaStressPropagate` |
| `vonMisesSafetyFactor` | sigmaXx (Pa), sigmaYy (Pa), sigmaZz (Pa), sigmaXy (Pa), sigmaYz (Pa), sigmaZx (Pa), sy (Pa) | safetyFactor (no unit), noLoad (no unit) | `vonMisesSafetyFactorU`, `vonMisesSafetyFactorPropagate` |
| `trescaSafetyFactor` | s1 (Pa), s2 (Pa), s3 (Pa), sy (Pa) | safetyFactor (no unit), noLoad (no unit) | `trescaSafetyFactorU`, `trescaSafetyFactorPropagate` |
| `maxNormalStressSafetyFactor` | s1 (Pa), s3 (Pa), sut (Pa), suc (Pa) | safetyFactor (no unit), noLoad (no unit) | `maxNormalStressSafetyFactorU`, `maxNormalStressSafetyFactorPropagate` |
| `coulombMohrSafetyFactor` | s1 (Pa), s3 (Pa), sut (Pa), suc (Pa) | safetyFactor (no unit), noLoad (no unit) | `coulombMohrSafetyFactorU`, `coulombMohrSafetyFactorPropagate` |
| `modifiedMohrSafetyFactor` | s1 (Pa), s3 (Pa), sut (Pa), suc (Pa) | safetyFactor (no unit), noLoad (no unit) | `modifiedMohrSafetyFactorU`, `modifiedMohrSafetyFactorPropagate` |
| `enduranceLimitEstimate` | sut (Pa) | sePrime (Pa) |  |
| `enduranceLimitEstimateWith` | settings (no unit), sut (Pa) | sePrime (Pa) |  |
| `sizeFactor` | setKey (no unit), diameter (m) | kb (no unit) |  |
| `surfaceFactor` | sut (Pa), a (no unit), b (no unit) | ka (no unit) | `surfaceFactorU`, `surfaceFactorPropagate` |
| `marinEnduranceLimit` | sePrime (Pa), surface (no unit), size (no unit), load (no unit), temperature (no unit), reliability (no unit), miscellaneous (no unit) | se (Pa), used (no unit) |  |
| `basquinStrength` | cycles (no unit), sut (Pa), se (Pa), f (no unit) | strength (Pa) | `basquinStrengthU`, `basquinStrengthPropagate` |
| `basquinCycles` | saReversed (Pa), sut (Pa), se (Pa), f (no unit) | cycles (no unit), noFailure (no unit) | `basquinCyclesU`, `basquinCyclesPropagate` |
| `modifiedGoodman` | sa (Pa), sm (Pa), se (Pa), sut (Pa) | safetyFactor (no unit), noLoad (no unit) | `modifiedGoodmanU`, `modifiedGoodmanPropagate` |
| `soderberg` | sa (Pa), sm (Pa), se (Pa), sy (Pa) | safetyFactor (no unit), noLoad (no unit) | `soderbergU`, `soderbergPropagate` |
| `gerber` | sa (Pa), sm (Pa), se (Pa), sut (Pa) | safetyFactor (no unit), noLoad (no unit) | `gerberU`, `gerberPropagate` |
| `elliptic` | sa (Pa), sm (Pa), se (Pa), sy (Pa) | safetyFactor (no unit), noLoad (no unit) | `ellipticU`, `ellipticPropagate` |
| `langerFirstCycle` | sa (Pa), sm (Pa), sy (Pa) | safetyFactor (no unit), noLoad (no unit) | `langerFirstCycleU`, `langerFirstCyclePropagate` |
| `palmgrenMinerDamage` | applied (no unit), toFailure (no unit) | damage (no unit) |  |
| `hertzSphereContact` | force (N), e1 (Pa), nu1 (no unit), d1 (m), e2 (Pa), nu2 (no unit), d2 (m) | a (m), pMax (Pa), approach (m) |  |
| `hertzCylinderContact` | force (N), e1 (Pa), nu1 (no unit), d1 (m), e2 (Pa), nu2 (no unit), d2 (m), length (m) | b (m), pMax (Pa) |  |
| `boltStiffness` | ad (m2), at (m2), e (Pa), lT (m), lD (m) | kb (N/m) | `boltStiffnessU`, `boltStiffnessPropagate` |
| `clampedMemberStiffness` | d (m), dW (m), layers (no unit) | km (N/m) |  |
| `clampedMemberStiffnessWith` | settings (no unit), d (m), dW (m), layers (no unit) | km (N/m) |  |
| `boltedJoint` | kb (N/m), km (N/m), fi (N), p (N), at (m2), sp (Pa), nBolts (no unit) | c (no unit), separationFactor (no unit), boltStress (Pa), proofFactor (no unit), loadFactor (no unit) |  |
| `boltTorque` | k (no unit), d (m), force (N) | torque (N m) | `boltTorqueU`, `boltTorquePropagate` |
| `helicalSpringDirectShearFactor` | c (no unit) | ks (no unit) | `helicalSpringDirectShearFactorU`, `helicalSpringDirectShearFactorPropagate` |
| `helicalSpringStress` | force (N), dMean (m), d (m) | tau (Pa) | `helicalSpringStressU`, `helicalSpringStressPropagate` |
| `helicalSpringStressK` | force (N), dMean (m), d (m), k (no unit) | tau (Pa) | `helicalSpringStressKU`, `helicalSpringStressKPropagate` |
| `helicalSpringRate` | g (Pa), d (m), dMean (m), na (no unit) | rate (N/m) | `helicalSpringRateU`, `helicalSpringRatePropagate` |
| `helicalSpringActiveCoils` | endType (no unit), nt (no unit) | na (no unit) |  |
| `helicalSpringSolidLength` | endType (no unit), d (m), nt (no unit) | length (m) |  |
| `helicalSpringSurgeFrequency` | hold (no unit), g (Pa), d (m), dMean (m), na (no unit), rho (kg/m3) | frequency (Hz) |  |
| `shaftDiameterDeGoodman` | ma (N m), mm (N m), ta (N m), tm (N m), se (Pa), sut (Pa), kf (no unit), kfs (no unit), n (no unit) | diameter (m) | `shaftDiameterDeGoodmanU`, `shaftDiameterDeGoodmanPropagate` |
| `shaftDiameterDeElliptic` | ma (N m), mm (N m), ta (N m), tm (N m), se (Pa), sy (Pa), kf (no unit), kfs (no unit), n (no unit) | diameter (m) | `shaftDiameterDeEllipticU`, `shaftDiameterDeEllipticPropagate` |
| `shaftSafetyFactorDeGoodman` | d (m), ma (N m), mm (N m), ta (N m), tm (N m), se (Pa), sut (Pa), kf (no unit), kfs (no unit) | safetyFactor (no unit) | `shaftSafetyFactorDeGoodmanU`, `shaftSafetyFactorDeGoodmanPropagate` |
| `shaftSafetyFactorDeElliptic` | d (m), ma (N m), mm (N m), ta (N m), tm (N m), se (Pa), sy (Pa), kf (no unit), kfs (no unit) | safetyFactor (no unit) | `shaftSafetyFactorDeEllipticU`, `shaftSafetyFactorDeEllipticPropagate` |
| `gearToothBendingStress` | wt (N), b (m), m (m), y (no unit), k (no unit) | sigma (Pa) | `gearToothBendingStressU`, `gearToothBendingStressPropagate` |
| `gearToothContactStress` | wt (N), b (m), d1 (m), d2 (m), pressureAngle (rad), ze (Pa sqrt(m)), k (no unit) | sigma (Pa) | `gearToothContactStressU`, `gearToothContactStressPropagate` |
| `elasticCoefficient` | e1 (Pa), nu1 (no unit), e2 (Pa), nu2 (no unit) | ze (Pa sqrt(m)) | `elasticCoefficientU`, `elasticCoefficientPropagate` |
| `bearingEquivalentRadialLoad` | fr (N), fa (N), x (no unit), y (no unit), v (no unit) | load (N), isFloored (no unit) | `bearingEquivalentRadialLoadU`, `bearingEquivalentRadialLoadPropagate` |
| `bearingL10Life` | c10 (N), p (N), exponent (no unit) | life (million revolutions) | `bearingL10LifeU`, `bearingL10LifePropagate` |
| `bearingL10LifeWith` | settings (no unit), kind (no unit), c10 (N), p (N) | life (million revolutions) |  |
| `bearingL10Hours` | c10 (N), p (N), exponent (no unit), speedRevPerS (no unit) | hours (no unit) | `bearingL10HoursU`, `bearingL10HoursPropagate` |
| `bearingL10HoursWith` | settings (no unit), kind (no unit), c10 (N), p (N), speedRevPerS (no unit) | hours (no unit) |  |
| `fatigueNotchFactor` | kt (no unit), q (no unit) | kf (no unit) | `fatigueNotchFactorU`, `fatigueNotchFactorPropagate` |
| `notchSensitivityPeterson` | r (m), a (m) | q (no unit) | `notchSensitivityPetersonU`, `notchSensitivityPetersonPropagate` |
| `notchSensitivityNeuber` | r (m), rho (m) | q (no unit) | `notchSensitivityNeuberU`, `notchSensitivityNeuberPropagate` |
| `modeIStressIntensity` | sigma (Pa), a (m), y (no unit) | kPaSqrt (m) | `modeIStressIntensityU`, `modeIStressIntensityPropagate` |
| `criticalCrackLength` | kicPaSqrt (m), sigma (Pa), y (no unit) | a (m) | `criticalCrackLengthU`, `criticalCrackLengthPropagate` |
| `parisCToSi` | c (no unit), m (no unit) | cSi (no unit) | `parisCToSiU`, `parisCToSiPropagate` |
| `parisCycles` | a0 (m), af (m), deltaSigma (Pa), y (no unit), c (no unit), m (no unit) | cycles (no unit) | `parisCyclesU`, `parisCyclesPropagate` |
| `sinesCriterion` | tauOctA (Pa), sigmaHMean (Pa), alpha (no unit), beta (Pa) | n (no unit) | `sinesCriterionU`, `sinesCriterionPropagate` |
| `crosslandCriterion` | sqrtJ2A (Pa), sigmaHMax (Pa), alpha (no unit), beta (Pa) | n (no unit) | `crosslandCriterionU`, `crosslandCriterionPropagate` |
| `sinesBeta` | f (Pa) | beta (Pa) | `sinesBetaU`, `sinesBetaPropagate` |
| `crosslandAlpha` | t (Pa), f (Pa) | alpha (no unit) | `crosslandAlphaU`, `crosslandAlphaPropagate` |
| `curvedBeamStress` | moment (N m), force (N), area (m2), rC (m), e (m), rI (m), rO (m) | inner (Pa), outer (Pa) |  |
| `neutralRadiusRectangle` | rI (m), h (m) | r (N m) | `neutralRadiusRectangleU`, `neutralRadiusRectanglePropagate` |
| `neutralRadiusCircle` | rC (m), radius (m) | r (N m) | `neutralRadiusCircleU`, `neutralRadiusCirclePropagate` |
| `neutralRadiusTrapezoid` | rI (m), h (m), bI (m), bO (m) | r (N m) | `neutralRadiusTrapezoidU`, `neutralRadiusTrapezoidPropagate` |
| `neutralRadiusTSection` | rI (m), flangeWidth (m), flangeThickness (m), webThickness (m), webHeight (m) | r (N m) | `neutralRadiusTSectionU`, `neutralRadiusTSectionPropagate` |
| `curvedBeamEccentricityRectangle` | rI (m), h (m) | e (m) | `curvedBeamEccentricityRectangleU`, `curvedBeamEccentricityRectanglePropagate` |
| `curvedBeamEccentricityCircle` | rC (m), radius (m) | e (m) | `curvedBeamEccentricityCircleU`, `curvedBeamEccentricityCirclePropagate` |
| `interferenceFitPressure` | delta (m), r (m), rI (m), rO (m), eI (Pa), nuI (no unit), eO (Pa), nuO (no unit) | pressure (Pa) | `interferenceFitPressureU`, `interferenceFitPressurePropagate` |
| `interferenceFitStresses` | delta (m), r (m), rI (m), rO (m), eI (Pa), nuI (no unit), eO (Pa), nuO (no unit) | pressure (Pa), hubContactHoop (Pa), hubOuterHoop (Pa), shaftContactHoop (Pa), shaftBoreHoop (Pa) |  |
| `interferenceFitCapacity` | pressure (Pa), mu (no unit), r (m), length (m) | axialForce (N), torque (N m) |  |
| `filletWeldGroupStress` | welds (no unit), fx (N), fy (N), fz (N), mx (N m), my (N m), torsion (N m) | centroidX (m), centroidY (m), area (m2), iXx (m4), iYy (m4), iXy (m4), maxStress (Pa), pointX (m), pointY (m), weld (no unit) |  |
| `powerScrewRaiseTorque` | force (N), d (m), lead (m), mu (no unit), alpha (rad), collarMu (no unit), collarD (m) | torque (N m) | `powerScrewRaiseTorqueU`, `powerScrewRaiseTorquePropagate` |
| `powerScrewLowerTorque` | force (N), d (m), lead (m), mu (no unit), alpha (rad), collarMu (no unit), collarD (m) | torque (N m) | `powerScrewLowerTorqueU`, `powerScrewLowerTorquePropagate` |
| `powerScrewEfficiency` | force (N), lead (m), torque (N m) | efficiency (no unit) | `powerScrewEfficiencyU`, `powerScrewEfficiencyPropagate` |
| `powerScrewSelfLocking` | d (m), lead (m), mu (no unit), alpha (rad) | isSelfLocking (no unit) |  |
| `clutchTorqueUniformWear` | faces (no unit), mu (no unit), force (N), rI (m), rO (m) | torque (N m) | `clutchTorqueUniformWearU`, `clutchTorqueUniformWearPropagate` |
| `clutchTorqueUniformPressure` | faces (no unit), mu (no unit), force (N), rI (m), rO (m) | torque (N m) | `clutchTorqueUniformPressureU`, `clutchTorqueUniformPressurePropagate` |
| `octahedralShearStressBatch` | s1 (Pa), s2 (Pa), s3 (Pa) | a list of values |  |
| `trescaStressBatch` | s1 (Pa), s2 (Pa), s3 (Pa) | a list of values |  |
| `helicalSpringStressBatch` | force (N), dMean (m), d (m) | a list of values |  |
| `helicalSpringRateBatch` | g (Pa), d (m), dMean (m), na (no unit) | a list of values |  |
| `boltTorqueBatch` | k (no unit), d (m), force (N) | a list of values |  |
| `gearToothBendingStressBatch` | wt (N), b (m), m (m), y (no unit), k (no unit) | a list of values |  |
| `enduranceLimitEstimateBatch` | settings (no unit), sut (Pa) | a list of values |  |

<!-- functions: end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-machdesign/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
