// DO NOT EDIT. Written by tools/gen_kotlin.py from the Java sources of the package.
package com.ricemath.machdesign.kotlin

import com.ricemath.machdesign.Machdesign as J

/** The functions of machine design, one for each call of the Java package. SI units. */
object Machdesign {
    /** Value 0 of an enumerated argument. */
    const val END_PLAIN: Int = 0

    /** Value 1 of an enumerated argument. */
    const val END_PLAIN_GROUND: Int = 1

    /** Value 2 of an enumerated argument. */
    const val END_SQUARED: Int = 2

    /** Value 3 of an enumerated argument. */
    const val END_SQUARED_GROUND: Int = 3

    /** Value 0 of an enumerated argument. */
    const val HOLD_BOTH_HELD: Int = 0

    /** Value 1 of an enumerated argument. */
    const val HOLD_ONE_FREE: Int = 1

    /** Value 0 of an enumerated argument. */
    const val BEARING_BALL: Int = 0

    /** Value 1 of an enumerated argument. */
    const val BEARING_ROLLER: Int = 1

    /**
     * plane stress. Result types `Transform2D` and `MohrCircle2D`.
     *
     * @param sigmaX sigma x pa (Pa)
     * @param sigmaY sigma y pa (Pa)
     * @param tauXy tau xy pa (Pa)
     * @param theta theta rad (rad)
     * @return the result
     */
    fun stressTransform2d(sigmaX: Double, sigmaY: Double, tauXy: Double, theta: Double): J.StressTransform2dResult =
        J.stressTransform2d(sigmaX, sigmaY, tauXy, theta)

    /**
     * plane stress. Result types `Transform2D` and `MohrCircle2D`.
     *
     * @param sigmaX sigma x pa (Pa)
     * @param sigmaY sigma y pa (Pa)
     * @param tauXy tau xy pa (Pa)
     * @return the result
     */
    fun mohrCircle2d(sigmaX: Double, sigmaY: Double, tauXy: Double): J.MohrCircle2dResult =
        J.mohrCircle2d(sigmaX, sigmaY, tauXy)

    /**
     * from a `StressTensor3D` (xx, yy, zz, xy, yz, zx). Principal stresses are sorted from large to small.
     *
     * @param sigmaXx sigma xx pa (Pa)
     * @param sigmaYy sigma yy pa (Pa)
     * @param sigmaZz sigma zz pa (Pa)
     * @param sigmaXy sigma xy pa (Pa)
     * @param sigmaYz sigma yz pa (Pa)
     * @param sigmaZx sigma zx pa (Pa)
     * @return the result
     */
    fun stressInvariants3d(sigmaXx: Double, sigmaYy: Double, sigmaZz: Double, sigmaXy: Double, sigmaYz: Double, sigmaZx: Double): J.StressInvariants3dResult =
        J.stressInvariants3d(sigmaXx, sigmaYy, sigmaZz, sigmaXy, sigmaYz, sigmaZx)

    /**
     * from a `StressTensor3D` (xx, yy, zz, xy, yz, zx). Principal stresses are sorted from large to small.
     *
     * @param sigmaXx sigma xx pa (Pa)
     * @param sigmaYy sigma yy pa (Pa)
     * @param sigmaZz sigma zz pa (Pa)
     * @param sigmaXy sigma xy pa (Pa)
     * @param sigmaYz sigma yz pa (Pa)
     * @param sigmaZx sigma zx pa (Pa)
     * @return the result
     */
    fun principalStresses3d(sigmaXx: Double, sigmaYy: Double, sigmaZz: Double, sigmaXy: Double, sigmaYz: Double, sigmaZx: Double): J.PrincipalStresses3dResult =
        J.principalStresses3d(sigmaXx, sigmaYy, sigmaZz, sigmaXy, sigmaYz, sigmaZx)

    /**
     * `octahedral_shear_stress` (SI units).
     *
     * @param s1 s1 pa (Pa)
     * @param s2 s2 pa (Pa)
     * @param s3 s3 pa (Pa)
     * @return the result
     */
    fun octahedralShearStress(s1: Double, s2: Double, s3: Double): Double =
        J.octahedralShearStress(s1, s2, s3)

    /**
     * The `octahedral_shear_stress` call with uncertain arguments.
     *
     * @param s1 s1 pa (Pa) with a standard deviation
     * @param s2 s2 pa (Pa) with a standard deviation
     * @param s3 s3 pa (Pa) with a standard deviation
     * @return the result
     */
    fun octahedralShearStressU(s1: Measured, s2: Measured, s3: Measured): Uncertain =
        J.octahedralShearStressU(s1, s2, s3)

    /**
     * The `octahedral_shear_stress` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun octahedralShearStressPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.octahedralShearStressPropagate(inputs, correlation)

    /**
     * `von_mises_stress` (SI units).
     *
     * @param sigmaXx sigma xx pa (Pa)
     * @param sigmaYy sigma yy pa (Pa)
     * @param sigmaZz sigma zz pa (Pa)
     * @param sigmaXy sigma xy pa (Pa)
     * @param sigmaYz sigma yz pa (Pa)
     * @param sigmaZx sigma zx pa (Pa)
     * @return the result
     */
    fun vonMisesStress(sigmaXx: Double, sigmaYy: Double, sigmaZz: Double, sigmaXy: Double, sigmaYz: Double, sigmaZx: Double): Double =
        J.vonMisesStress(sigmaXx, sigmaYy, sigmaZz, sigmaXy, sigmaYz, sigmaZx)

    /**
     * The `von_mises_stress` call with uncertain arguments.
     *
     * @param sigmaXx sigma xx pa (Pa) with a standard deviation
     * @param sigmaYy sigma yy pa (Pa) with a standard deviation
     * @param sigmaZz sigma zz pa (Pa) with a standard deviation
     * @param sigmaXy sigma xy pa (Pa) with a standard deviation
     * @param sigmaYz sigma yz pa (Pa) with a standard deviation
     * @param sigmaZx sigma zx pa (Pa) with a standard deviation
     * @return the result
     */
    fun vonMisesStressU(sigmaXx: Measured, sigmaYy: Measured, sigmaZz: Measured, sigmaXy: Measured, sigmaYz: Measured, sigmaZx: Measured): Uncertain =
        J.vonMisesStressU(sigmaXx, sigmaYy, sigmaZz, sigmaXy, sigmaYz, sigmaZx)

    /**
     * The `von_mises_stress` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun vonMisesStressPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.vonMisesStressPropagate(inputs, correlation)

    /**
     * `tresca_stress` (SI units).
     *
     * @param s1 s1 pa (Pa)
     * @param s2 s2 pa (Pa)
     * @param s3 s3 pa (Pa)
     * @return the result
     */
    fun trescaStress(s1: Double, s2: Double, s3: Double): Double =
        J.trescaStress(s1, s2, s3)

    /**
     * The `tresca_stress` call with uncertain arguments.
     *
     * @param s1 s1 pa (Pa) with a standard deviation
     * @param s2 s2 pa (Pa) with a standard deviation
     * @param s3 s3 pa (Pa) with a standard deviation
     * @return the result
     */
    fun trescaStressU(s1: Measured, s2: Measured, s3: Measured): Uncertain =
        J.trescaStressU(s1, s2, s3)

    /**
     * The `tresca_stress` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun trescaStressPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.trescaStressPropagate(inputs, correlation)

    /**
     * `von_mises_safety_factor` (SI units).
     *
     * @param sigmaXx sigma xx pa (Pa)
     * @param sigmaYy sigma yy pa (Pa)
     * @param sigmaZz sigma zz pa (Pa)
     * @param sigmaXy sigma xy pa (Pa)
     * @param sigmaYz sigma yz pa (Pa)
     * @param sigmaZx sigma zx pa (Pa)
     * @param sy sy pa (Pa)
     * @return the result
     */
    fun vonMisesSafetyFactor(sigmaXx: Double, sigmaYy: Double, sigmaZz: Double, sigmaXy: Double, sigmaYz: Double, sigmaZx: Double, sy: Double): J.VonMisesSafetyFactorResult =
        J.vonMisesSafetyFactor(sigmaXx, sigmaYy, sigmaZz, sigmaXy, sigmaYz, sigmaZx, sy)

    /**
     * The `von_mises_safety_factor` call with uncertain arguments.
     *
     * @param sigmaXx sigma xx pa (Pa) with a standard deviation
     * @param sigmaYy sigma yy pa (Pa) with a standard deviation
     * @param sigmaZz sigma zz pa (Pa) with a standard deviation
     * @param sigmaXy sigma xy pa (Pa) with a standard deviation
     * @param sigmaYz sigma yz pa (Pa) with a standard deviation
     * @param sigmaZx sigma zx pa (Pa) with a standard deviation
     * @param sy sy pa (Pa) with a standard deviation
     * @return the result
     */
    fun vonMisesSafetyFactorU(sigmaXx: Measured, sigmaYy: Measured, sigmaZz: Measured, sigmaXy: Measured, sigmaYz: Measured, sigmaZx: Measured, sy: Measured): Uncertain =
        J.vonMisesSafetyFactorU(sigmaXx, sigmaYy, sigmaZz, sigmaXy, sigmaYz, sigmaZx, sy)

    /**
     * The `von_mises_safety_factor` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun vonMisesSafetyFactorPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.vonMisesSafetyFactorPropagate(inputs, correlation)

    /**
     * `tresca_safety_factor` (SI units).
     *
     * @param s1 s1 pa (Pa)
     * @param s2 s2 pa (Pa)
     * @param s3 s3 pa (Pa)
     * @param sy sy pa (Pa)
     * @return the result
     */
    fun trescaSafetyFactor(s1: Double, s2: Double, s3: Double, sy: Double): J.TrescaSafetyFactorResult =
        J.trescaSafetyFactor(s1, s2, s3, sy)

    /**
     * The `tresca_safety_factor` call with uncertain arguments.
     *
     * @param s1 s1 pa (Pa) with a standard deviation
     * @param s2 s2 pa (Pa) with a standard deviation
     * @param s3 s3 pa (Pa) with a standard deviation
     * @param sy sy pa (Pa) with a standard deviation
     * @return the result
     */
    fun trescaSafetyFactorU(s1: Measured, s2: Measured, s3: Measured, sy: Measured): Uncertain =
        J.trescaSafetyFactorU(s1, s2, s3, sy)

    /**
     * The `tresca_safety_factor` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun trescaSafetyFactorPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.trescaSafetyFactorPropagate(inputs, correlation)

    /**
     * `max_normal_stress_safety_factor` (SI units).
     *
     * @param s1 s1 pa (Pa)
     * @param s3 s3 pa (Pa)
     * @param sut sut pa (Pa)
     * @param suc suc pa (Pa)
     * @return the result
     */
    fun maxNormalStressSafetyFactor(s1: Double, s3: Double, sut: Double, suc: Double): J.MaxNormalStressSafetyFactorResult =
        J.maxNormalStressSafetyFactor(s1, s3, sut, suc)

    /**
     * The `max_normal_stress_safety_factor` call with uncertain arguments.
     *
     * @param s1 s1 pa (Pa) with a standard deviation
     * @param s3 s3 pa (Pa) with a standard deviation
     * @param sut sut pa (Pa) with a standard deviation
     * @param suc suc pa (Pa) with a standard deviation
     * @return the result
     */
    fun maxNormalStressSafetyFactorU(s1: Measured, s3: Measured, sut: Measured, suc: Measured): Uncertain =
        J.maxNormalStressSafetyFactorU(s1, s3, sut, suc)

    /**
     * The `max_normal_stress_safety_factor` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun maxNormalStressSafetyFactorPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.maxNormalStressSafetyFactorPropagate(inputs, correlation)

    /**
     * `coulomb_mohr_safety_factor` (SI units).
     *
     * @param s1 s1 pa (Pa)
     * @param s3 s3 pa (Pa)
     * @param sut sut pa (Pa)
     * @param suc suc pa (Pa)
     * @return the result
     */
    fun coulombMohrSafetyFactor(s1: Double, s3: Double, sut: Double, suc: Double): J.CoulombMohrSafetyFactorResult =
        J.coulombMohrSafetyFactor(s1, s3, sut, suc)

    /**
     * The `coulomb_mohr_safety_factor` call with uncertain arguments.
     *
     * @param s1 s1 pa (Pa) with a standard deviation
     * @param s3 s3 pa (Pa) with a standard deviation
     * @param sut sut pa (Pa) with a standard deviation
     * @param suc suc pa (Pa) with a standard deviation
     * @return the result
     */
    fun coulombMohrSafetyFactorU(s1: Measured, s3: Measured, sut: Measured, suc: Measured): Uncertain =
        J.coulombMohrSafetyFactorU(s1, s3, sut, suc)

    /**
     * The `coulomb_mohr_safety_factor` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun coulombMohrSafetyFactorPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.coulombMohrSafetyFactorPropagate(inputs, correlation)

    /**
     * `modified_mohr_safety_factor` (SI units).
     *
     * @param s1 s1 pa (Pa)
     * @param s3 s3 pa (Pa)
     * @param sut sut pa (Pa)
     * @param suc suc pa (Pa)
     * @return the result
     */
    fun modifiedMohrSafetyFactor(s1: Double, s3: Double, sut: Double, suc: Double): J.ModifiedMohrSafetyFactorResult =
        J.modifiedMohrSafetyFactor(s1, s3, sut, suc)

    /**
     * The `modified_mohr_safety_factor` call with uncertain arguments.
     *
     * @param s1 s1 pa (Pa) with a standard deviation
     * @param s3 s3 pa (Pa) with a standard deviation
     * @param sut sut pa (Pa) with a standard deviation
     * @param suc suc pa (Pa) with a standard deviation
     * @return the result
     */
    fun modifiedMohrSafetyFactorU(s1: Measured, s3: Measured, sut: Measured, suc: Measured): Uncertain =
        J.modifiedMohrSafetyFactorU(s1, s3, sut, suc)

    /**
     * The `modified_mohr_safety_factor` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun modifiedMohrSafetyFactorPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.modifiedMohrSafetyFactorPropagate(inputs, correlation)

    /**
     * `endurance_limit_estimate` (SI units).
     *
     * @param sut sut pa (Pa)
     * @return the result
     */
    fun enduranceLimitEstimate(sut: Double): Double =
        J.enduranceLimitEstimate(sut)

    /**
     * `endurance_limit_estimate_with` (SI units).
     *
     * @param settings settings (no unit)
     * @param sut sut pa (Pa)
     * @return the result
     */
    fun enduranceLimitEstimateWith(settings: Settings, sut: Double): Double =
        J.enduranceLimitEstimateWith(settings, sut)

    /**
     * `size_factor` (SI units).
     *
     * @param setKey set key (no unit)
     * @param diameter diameter m (m)
     * @return the result
     */
    fun sizeFactor(setKey: String, diameter: Double): Double =
        J.sizeFactor(setKey, diameter)

    /**
     * `surface_factor` (SI units).
     *
     * @param sut sut pa (Pa)
     * @param a a (no unit)
     * @param b b (no unit)
     * @return the result
     */
    fun surfaceFactor(sut: Double, a: Double, b: Double): Double =
        J.surfaceFactor(sut, a, b)

    /**
     * The `surface_factor` call with uncertain arguments.
     *
     * @param sut sut pa (Pa) with a standard deviation
     * @param a a (no unit) with a standard deviation
     * @param b b (no unit) with a standard deviation
     * @return the result
     */
    fun surfaceFactorU(sut: Measured, a: Measured, b: Measured): Uncertain =
        J.surfaceFactorU(sut, a, b)

    /**
     * The `surface_factor` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun surfaceFactorPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.surfaceFactorPropagate(inputs, correlation)

    /**
     * `marin_endurance_limit` (SI units).
     *
     * @param sePrime se prime pa (Pa)
     * @param surface surface (no unit) (null for none)
     * @param size size (no unit) (null for none)
     * @param load load (no unit) (null for none)
     * @param temperature temperature (no unit) (null for none)
     * @param reliability reliability (no unit) (null for none)
     * @param miscellaneous miscellaneous (no unit) (null for none)
     * @return the result
     */
    fun marinEnduranceLimit(sePrime: Double, surface: Double? = null, size: Double? = null, load: Double? = null, temperature: Double? = null, reliability: Double? = null, miscellaneous: Double? = null): J.MarinEnduranceLimitResult =
        J.marinEnduranceLimit(sePrime, surface, size, load, temperature, reliability, miscellaneous)

    /**
     * `basquin_strength` (SI units).
     *
     * @param cycles cycles (no unit)
     * @param sut sut pa (Pa)
     * @param se se pa (Pa)
     * @param f f (no unit)
     * @return the result
     */
    fun basquinStrength(cycles: Double, sut: Double, se: Double, f: Double): Double =
        J.basquinStrength(cycles, sut, se, f)

    /**
     * The `basquin_strength` call with uncertain arguments.
     *
     * @param cycles cycles (no unit) with a standard deviation
     * @param sut sut pa (Pa) with a standard deviation
     * @param se se pa (Pa) with a standard deviation
     * @param f f (no unit) with a standard deviation
     * @return the result
     */
    fun basquinStrengthU(cycles: Measured, sut: Measured, se: Measured, f: Measured): Uncertain =
        J.basquinStrengthU(cycles, sut, se, f)

    /**
     * The `basquin_strength` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun basquinStrengthPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.basquinStrengthPropagate(inputs, correlation)

    /**
     * `basquin_cycles` (SI units).
     *
     * @param saReversed sa reversed pa (Pa)
     * @param sut sut pa (Pa)
     * @param se se pa (Pa)
     * @param f f (no unit)
     * @return the result
     */
    fun basquinCycles(saReversed: Double, sut: Double, se: Double, f: Double): J.BasquinCyclesResult =
        J.basquinCycles(saReversed, sut, se, f)

    /**
     * The `basquin_cycles` call with uncertain arguments.
     *
     * @param saReversed sa reversed pa (Pa) with a standard deviation
     * @param sut sut pa (Pa) with a standard deviation
     * @param se se pa (Pa) with a standard deviation
     * @param f f (no unit) with a standard deviation
     * @return the result
     */
    fun basquinCyclesU(saReversed: Measured, sut: Measured, se: Measured, f: Measured): Uncertain =
        J.basquinCyclesU(saReversed, sut, se, f)

    /**
     * The `basquin_cycles` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun basquinCyclesPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.basquinCyclesPropagate(inputs, correlation)

    /**
     * `modified_goodman` (SI units).
     *
     * @param sa sa pa (Pa)
     * @param sm sm pa (Pa)
     * @param se se pa (Pa)
     * @param sut sut pa (Pa)
     * @return the result
     */
    fun modifiedGoodman(sa: Double, sm: Double, se: Double, sut: Double): J.ModifiedGoodmanResult =
        J.modifiedGoodman(sa, sm, se, sut)

    /**
     * The `modified_goodman` call with uncertain arguments.
     *
     * @param sa sa pa (Pa) with a standard deviation
     * @param sm sm pa (Pa) with a standard deviation
     * @param se se pa (Pa) with a standard deviation
     * @param sut sut pa (Pa) with a standard deviation
     * @return the result
     */
    fun modifiedGoodmanU(sa: Measured, sm: Measured, se: Measured, sut: Measured): Uncertain =
        J.modifiedGoodmanU(sa, sm, se, sut)

    /**
     * The `modified_goodman` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun modifiedGoodmanPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.modifiedGoodmanPropagate(inputs, correlation)

    /**
     * `soderberg` (SI units).
     *
     * @param sa sa pa (Pa)
     * @param sm sm pa (Pa)
     * @param se se pa (Pa)
     * @param sy sy pa (Pa)
     * @return the result
     */
    fun soderberg(sa: Double, sm: Double, se: Double, sy: Double): J.SoderbergResult =
        J.soderberg(sa, sm, se, sy)

    /**
     * The `soderberg` call with uncertain arguments.
     *
     * @param sa sa pa (Pa) with a standard deviation
     * @param sm sm pa (Pa) with a standard deviation
     * @param se se pa (Pa) with a standard deviation
     * @param sy sy pa (Pa) with a standard deviation
     * @return the result
     */
    fun soderbergU(sa: Measured, sm: Measured, se: Measured, sy: Measured): Uncertain =
        J.soderbergU(sa, sm, se, sy)

    /**
     * The `soderberg` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun soderbergPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.soderbergPropagate(inputs, correlation)

    /**
     * `gerber` (SI units).
     *
     * @param sa sa pa (Pa)
     * @param sm sm pa (Pa)
     * @param se se pa (Pa)
     * @param sut sut pa (Pa)
     * @return the result
     */
    fun gerber(sa: Double, sm: Double, se: Double, sut: Double): J.GerberResult =
        J.gerber(sa, sm, se, sut)

    /**
     * The `gerber` call with uncertain arguments.
     *
     * @param sa sa pa (Pa) with a standard deviation
     * @param sm sm pa (Pa) with a standard deviation
     * @param se se pa (Pa) with a standard deviation
     * @param sut sut pa (Pa) with a standard deviation
     * @return the result
     */
    fun gerberU(sa: Measured, sm: Measured, se: Measured, sut: Measured): Uncertain =
        J.gerberU(sa, sm, se, sut)

    /**
     * The `gerber` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun gerberPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.gerberPropagate(inputs, correlation)

    /**
     * `elliptic` (SI units).
     *
     * @param sa sa pa (Pa)
     * @param sm sm pa (Pa)
     * @param se se pa (Pa)
     * @param sy sy pa (Pa)
     * @return the result
     */
    fun elliptic(sa: Double, sm: Double, se: Double, sy: Double): J.EllipticResult =
        J.elliptic(sa, sm, se, sy)

    /**
     * The `elliptic` call with uncertain arguments.
     *
     * @param sa sa pa (Pa) with a standard deviation
     * @param sm sm pa (Pa) with a standard deviation
     * @param se se pa (Pa) with a standard deviation
     * @param sy sy pa (Pa) with a standard deviation
     * @return the result
     */
    fun ellipticU(sa: Measured, sm: Measured, se: Measured, sy: Measured): Uncertain =
        J.ellipticU(sa, sm, se, sy)

    /**
     * The `elliptic` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun ellipticPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.ellipticPropagate(inputs, correlation)

    /**
     * `langer_first_cycle` (SI units).
     *
     * @param sa sa pa (Pa)
     * @param sm sm pa (Pa)
     * @param sy sy pa (Pa)
     * @return the result
     */
    fun langerFirstCycle(sa: Double, sm: Double, sy: Double): J.LangerFirstCycleResult =
        J.langerFirstCycle(sa, sm, sy)

    /**
     * The `langer_first_cycle` call with uncertain arguments.
     *
     * @param sa sa pa (Pa) with a standard deviation
     * @param sm sm pa (Pa) with a standard deviation
     * @param sy sy pa (Pa) with a standard deviation
     * @return the result
     */
    fun langerFirstCycleU(sa: Measured, sm: Measured, sy: Measured): Uncertain =
        J.langerFirstCycleU(sa, sm, sy)

    /**
     * The `langer_first_cycle` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun langerFirstCyclePropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.langerFirstCyclePropagate(inputs, correlation)

    /**
     * `palmgren_miner_damage` (SI units).
     *
     * @param applied applied (no unit)
     * @param toFailure to failure (no unit)
     * @return the result
     */
    fun palmgrenMinerDamage(applied: DoubleArray, toFailure: DoubleArray): Double =
        J.palmgrenMinerDamage(applied, toFailure)

    /**
     * `hertz_sphere_contact` (SI units).
     *
     * @param force force n (N)
     * @param e1 e1 pa (Pa)
     * @param nu1 nu1 (no unit)
     * @param d1 d1 m (m) (null for none)
     * @param e2 e2 pa (Pa)
     * @param nu2 nu2 (no unit)
     * @param d2 d2 m (m) (null for none)
     * @return the result
     */
    fun hertzSphereContact(force: Double, e1: Double, nu1: Double, d1: Double? = null, e2: Double, nu2: Double, d2: Double? = null): J.HertzSphereContactResult =
        J.hertzSphereContact(force, e1, nu1, d1, e2, nu2, d2)

    /**
     * `hertz_cylinder_contact` (SI units).
     *
     * @param force force n (N)
     * @param e1 e1 pa (Pa)
     * @param nu1 nu1 (no unit)
     * @param d1 d1 m (m) (null for none)
     * @param e2 e2 pa (Pa)
     * @param nu2 nu2 (no unit)
     * @param d2 d2 m (m) (null for none)
     * @param length length m (m)
     * @return the result
     */
    fun hertzCylinderContact(force: Double, e1: Double, nu1: Double, d1: Double? = null, e2: Double, nu2: Double, d2: Double? = null, length: Double): J.HertzCylinderContactResult =
        J.hertzCylinderContact(force, e1, nu1, d1, e2, nu2, d2, length)

    /**
     * `bolt_stiffness` (SI units).
     *
     * @param ad ad m2 (m2)
     * @param at at m2 (m2)
     * @param e e pa (Pa)
     * @param lT l t m (m)
     * @param lD l d m (m)
     * @return the result
     */
    fun boltStiffness(ad: Double, at: Double, e: Double, lT: Double, lD: Double): Double =
        J.boltStiffness(ad, at, e, lT, lD)

    /**
     * The `bolt_stiffness` call with uncertain arguments.
     *
     * @param ad ad m2 (m2) with a standard deviation
     * @param at at m2 (m2) with a standard deviation
     * @param e e pa (Pa) with a standard deviation
     * @param lT l t m (m) with a standard deviation
     * @param lD l d m (m) with a standard deviation
     * @return the result
     */
    fun boltStiffnessU(ad: Measured, at: Measured, e: Measured, lT: Measured, lD: Measured): Uncertain =
        J.boltStiffnessU(ad, at, e, lT, lD)

    /**
     * The `bolt_stiffness` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun boltStiffnessPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.boltStiffnessPropagate(inputs, correlation)

    /**
     * `clamped_member_stiffness` (SI units).
     *
     * @param d d m (m)
     * @param dW d w m (m)
     * @param layers layers (no unit)
     * @return the result
     */
    fun clampedMemberStiffness(d: Double, dW: Double, layers: Array<Layer>): Double =
        J.clampedMemberStiffness(d, dW, layers)

    /**
     * `clamped_member_stiffness_with` (SI units).
     *
     * @param settings settings (no unit)
     * @param d d m (m)
     * @param dW d w m (m)
     * @param layers layers (no unit)
     * @return the result
     */
    fun clampedMemberStiffnessWith(settings: Settings, d: Double, dW: Double, layers: Array<Layer>): Double =
        J.clampedMemberStiffnessWith(settings, d, dW, layers)

    /**
     * `bolted_joint` (SI units).
     *
     * @param kb kb n per m (N/m)
     * @param km km n per m (N/m)
     * @param fi fi n (N)
     * @param p p n (N)
     * @param at at m2 (m2)
     * @param sp sp pa (Pa)
     * @param nBolts n bolts (no unit)
     * @return the result
     */
    fun boltedJoint(kb: Double, km: Double, fi: Double, p: Double, at: Double, sp: Double, nBolts: Int): J.BoltedJointResult =
        J.boltedJoint(kb, km, fi, p, at, sp, nBolts)

    /**
     * `bolt_torque` (SI units).
     *
     * @param k k (no unit)
     * @param d d m (m)
     * @param force force n (N)
     * @return the result
     */
    fun boltTorque(k: Double, d: Double, force: Double): Double =
        J.boltTorque(k, d, force)

    /**
     * The `bolt_torque` call with uncertain arguments.
     *
     * @param k k (no unit) with a standard deviation
     * @param d d m (m) with a standard deviation
     * @param force force n (N) with a standard deviation
     * @return the result
     */
    fun boltTorqueU(k: Measured, d: Measured, force: Measured): Uncertain =
        J.boltTorqueU(k, d, force)

    /**
     * The `bolt_torque` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun boltTorquePropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.boltTorquePropagate(inputs, correlation)

    /**
     * `helical_spring_direct_shear_factor` (SI units).
     *
     * @param c c (no unit)
     * @return the result
     */
    fun helicalSpringDirectShearFactor(c: Double): Double =
        J.helicalSpringDirectShearFactor(c)

    /**
     * The `helical_spring_direct_shear_factor` call with uncertain arguments.
     *
     * @param c c (no unit) with a standard deviation
     * @return the result
     */
    fun helicalSpringDirectShearFactorU(c: Measured): Uncertain =
        J.helicalSpringDirectShearFactorU(c)

    /**
     * The `helical_spring_direct_shear_factor` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun helicalSpringDirectShearFactorPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.helicalSpringDirectShearFactorPropagate(inputs, correlation)

    /**
     * `helical_spring_stress` (SI units).
     *
     * @param force force n (N)
     * @param dMean d mean m (m)
     * @param d d m (m)
     * @return the result
     */
    fun helicalSpringStress(force: Double, dMean: Double, d: Double): Double =
        J.helicalSpringStress(force, dMean, d)

    /**
     * The `helical_spring_stress` call with uncertain arguments.
     *
     * @param force force n (N) with a standard deviation
     * @param dMean d mean m (m) with a standard deviation
     * @param d d m (m) with a standard deviation
     * @return the result
     */
    fun helicalSpringStressU(force: Measured, dMean: Measured, d: Measured): Uncertain =
        J.helicalSpringStressU(force, dMean, d)

    /**
     * The `helical_spring_stress` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun helicalSpringStressPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.helicalSpringStressPropagate(inputs, correlation)

    /**
     * `helical_spring_stress_k` (SI units).
     *
     * @param force force n (N)
     * @param dMean d mean m (m)
     * @param d d m (m)
     * @param k k (no unit)
     * @return the result
     */
    fun helicalSpringStressK(force: Double, dMean: Double, d: Double, k: Double): Double =
        J.helicalSpringStressK(force, dMean, d, k)

    /**
     * The `helical_spring_stress_k` call with uncertain arguments.
     *
     * @param force force n (N) with a standard deviation
     * @param dMean d mean m (m) with a standard deviation
     * @param d d m (m) with a standard deviation
     * @param k k (no unit) with a standard deviation
     * @return the result
     */
    fun helicalSpringStressKU(force: Measured, dMean: Measured, d: Measured, k: Measured): Uncertain =
        J.helicalSpringStressKU(force, dMean, d, k)

    /**
     * The `helical_spring_stress_k` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun helicalSpringStressKPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.helicalSpringStressKPropagate(inputs, correlation)

    /**
     * `helical_spring_rate` (SI units).
     *
     * @param g g pa (Pa)
     * @param d d m (m)
     * @param dMean d mean m (m)
     * @param na na (no unit)
     * @return the result
     */
    fun helicalSpringRate(g: Double, d: Double, dMean: Double, na: Double): Double =
        J.helicalSpringRate(g, d, dMean, na)

    /**
     * The `helical_spring_rate` call with uncertain arguments.
     *
     * @param g g pa (Pa) with a standard deviation
     * @param d d m (m) with a standard deviation
     * @param dMean d mean m (m) with a standard deviation
     * @param na na (no unit) with a standard deviation
     * @return the result
     */
    fun helicalSpringRateU(g: Measured, d: Measured, dMean: Measured, na: Measured): Uncertain =
        J.helicalSpringRateU(g, d, dMean, na)

    /**
     * The `helical_spring_rate` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun helicalSpringRatePropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.helicalSpringRatePropagate(inputs, correlation)

    /**
     * `helical_spring_active_coils` (SI units).
     *
     * @param endType end type (no unit)
     * @param nt nt (no unit)
     * @return the result
     */
    fun helicalSpringActiveCoils(endType: Int, nt: Double): Double =
        J.helicalSpringActiveCoils(endType, nt)

    /**
     * `helical_spring_solid_length` (SI units).
     *
     * @param endType end type (no unit)
     * @param d d m (m)
     * @param nt nt (no unit)
     * @return the result
     */
    fun helicalSpringSolidLength(endType: Int, d: Double, nt: Double): Double =
        J.helicalSpringSolidLength(endType, d, nt)

    /**
     * `helical_spring_surge_frequency` (SI units).
     *
     * @param hold hold (no unit)
     * @param g g pa (Pa)
     * @param d d m (m)
     * @param dMean d mean m (m)
     * @param na na (no unit)
     * @param rho rho kg per m3 (kg/m3)
     * @return the result
     */
    fun helicalSpringSurgeFrequency(hold: Int, g: Double, d: Double, dMean: Double, na: Double, rho: Double): Double =
        J.helicalSpringSurgeFrequency(hold, g, d, dMean, na, rho)

    /**
     * `shaft_diameter_de_goodman` (SI units).
     *
     * @param ma ma n m (N m)
     * @param mm mm n m (N m)
     * @param ta ta n m (N m)
     * @param tm tm n m (N m)
     * @param se se pa (Pa)
     * @param sut sut pa (Pa)
     * @param kf kf (no unit)
     * @param kfs kfs (no unit)
     * @param n n (no unit)
     * @return the result
     */
    fun shaftDiameterDeGoodman(ma: Double, mm: Double, ta: Double, tm: Double, se: Double, sut: Double, kf: Double, kfs: Double, n: Double): Double =
        J.shaftDiameterDeGoodman(ma, mm, ta, tm, se, sut, kf, kfs, n)

    /**
     * The `shaft_diameter_de_goodman` call with uncertain arguments.
     *
     * @param ma ma n m (N m) with a standard deviation
     * @param mm mm n m (N m) with a standard deviation
     * @param ta ta n m (N m) with a standard deviation
     * @param tm tm n m (N m) with a standard deviation
     * @param se se pa (Pa) with a standard deviation
     * @param sut sut pa (Pa) with a standard deviation
     * @param kf kf (no unit) with a standard deviation
     * @param kfs kfs (no unit) with a standard deviation
     * @param n n (no unit) with a standard deviation
     * @return the result
     */
    fun shaftDiameterDeGoodmanU(ma: Measured, mm: Measured, ta: Measured, tm: Measured, se: Measured, sut: Measured, kf: Measured, kfs: Measured, n: Measured): Uncertain =
        J.shaftDiameterDeGoodmanU(ma, mm, ta, tm, se, sut, kf, kfs, n)

    /**
     * The `shaft_diameter_de_goodman` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun shaftDiameterDeGoodmanPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.shaftDiameterDeGoodmanPropagate(inputs, correlation)

    /**
     * `shaft_diameter_de_elliptic` (SI units).
     *
     * @param ma ma n m (N m)
     * @param mm mm n m (N m)
     * @param ta ta n m (N m)
     * @param tm tm n m (N m)
     * @param se se pa (Pa)
     * @param sy sy pa (Pa)
     * @param kf kf (no unit)
     * @param kfs kfs (no unit)
     * @param n n (no unit)
     * @return the result
     */
    fun shaftDiameterDeElliptic(ma: Double, mm: Double, ta: Double, tm: Double, se: Double, sy: Double, kf: Double, kfs: Double, n: Double): Double =
        J.shaftDiameterDeElliptic(ma, mm, ta, tm, se, sy, kf, kfs, n)

    /**
     * The `shaft_diameter_de_elliptic` call with uncertain arguments.
     *
     * @param ma ma n m (N m) with a standard deviation
     * @param mm mm n m (N m) with a standard deviation
     * @param ta ta n m (N m) with a standard deviation
     * @param tm tm n m (N m) with a standard deviation
     * @param se se pa (Pa) with a standard deviation
     * @param sy sy pa (Pa) with a standard deviation
     * @param kf kf (no unit) with a standard deviation
     * @param kfs kfs (no unit) with a standard deviation
     * @param n n (no unit) with a standard deviation
     * @return the result
     */
    fun shaftDiameterDeEllipticU(ma: Measured, mm: Measured, ta: Measured, tm: Measured, se: Measured, sy: Measured, kf: Measured, kfs: Measured, n: Measured): Uncertain =
        J.shaftDiameterDeEllipticU(ma, mm, ta, tm, se, sy, kf, kfs, n)

    /**
     * The `shaft_diameter_de_elliptic` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun shaftDiameterDeEllipticPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.shaftDiameterDeEllipticPropagate(inputs, correlation)

    /**
     * `shaft_safety_factor_de_goodman` (SI units).
     *
     * @param d d m (m)
     * @param ma ma n m (N m)
     * @param mm mm n m (N m)
     * @param ta ta n m (N m)
     * @param tm tm n m (N m)
     * @param se se pa (Pa)
     * @param sut sut pa (Pa)
     * @param kf kf (no unit)
     * @param kfs kfs (no unit)
     * @return the result
     */
    fun shaftSafetyFactorDeGoodman(d: Double, ma: Double, mm: Double, ta: Double, tm: Double, se: Double, sut: Double, kf: Double, kfs: Double): Double =
        J.shaftSafetyFactorDeGoodman(d, ma, mm, ta, tm, se, sut, kf, kfs)

    /**
     * The `shaft_safety_factor_de_goodman` call with uncertain arguments.
     *
     * @param d d m (m) with a standard deviation
     * @param ma ma n m (N m) with a standard deviation
     * @param mm mm n m (N m) with a standard deviation
     * @param ta ta n m (N m) with a standard deviation
     * @param tm tm n m (N m) with a standard deviation
     * @param se se pa (Pa) with a standard deviation
     * @param sut sut pa (Pa) with a standard deviation
     * @param kf kf (no unit) with a standard deviation
     * @param kfs kfs (no unit) with a standard deviation
     * @return the result
     */
    fun shaftSafetyFactorDeGoodmanU(d: Measured, ma: Measured, mm: Measured, ta: Measured, tm: Measured, se: Measured, sut: Measured, kf: Measured, kfs: Measured): Uncertain =
        J.shaftSafetyFactorDeGoodmanU(d, ma, mm, ta, tm, se, sut, kf, kfs)

    /**
     * The `shaft_safety_factor_de_goodman` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun shaftSafetyFactorDeGoodmanPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.shaftSafetyFactorDeGoodmanPropagate(inputs, correlation)

    /**
     * `shaft_safety_factor_de_elliptic` (SI units).
     *
     * @param d d m (m)
     * @param ma ma n m (N m)
     * @param mm mm n m (N m)
     * @param ta ta n m (N m)
     * @param tm tm n m (N m)
     * @param se se pa (Pa)
     * @param sy sy pa (Pa)
     * @param kf kf (no unit)
     * @param kfs kfs (no unit)
     * @return the result
     */
    fun shaftSafetyFactorDeElliptic(d: Double, ma: Double, mm: Double, ta: Double, tm: Double, se: Double, sy: Double, kf: Double, kfs: Double): Double =
        J.shaftSafetyFactorDeElliptic(d, ma, mm, ta, tm, se, sy, kf, kfs)

    /**
     * The `shaft_safety_factor_de_elliptic` call with uncertain arguments.
     *
     * @param d d m (m) with a standard deviation
     * @param ma ma n m (N m) with a standard deviation
     * @param mm mm n m (N m) with a standard deviation
     * @param ta ta n m (N m) with a standard deviation
     * @param tm tm n m (N m) with a standard deviation
     * @param se se pa (Pa) with a standard deviation
     * @param sy sy pa (Pa) with a standard deviation
     * @param kf kf (no unit) with a standard deviation
     * @param kfs kfs (no unit) with a standard deviation
     * @return the result
     */
    fun shaftSafetyFactorDeEllipticU(d: Measured, ma: Measured, mm: Measured, ta: Measured, tm: Measured, se: Measured, sy: Measured, kf: Measured, kfs: Measured): Uncertain =
        J.shaftSafetyFactorDeEllipticU(d, ma, mm, ta, tm, se, sy, kf, kfs)

    /**
     * The `shaft_safety_factor_de_elliptic` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun shaftSafetyFactorDeEllipticPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.shaftSafetyFactorDeEllipticPropagate(inputs, correlation)

    /**
     * `gear_tooth_bending_stress` (SI units).
     *
     * @param wt wt n (N)
     * @param b b m (m)
     * @param m m m (m)
     * @param y y (no unit)
     * @param k k (no unit)
     * @return the result
     */
    fun gearToothBendingStress(wt: Double, b: Double, m: Double, y: Double, k: Double): Double =
        J.gearToothBendingStress(wt, b, m, y, k)

    /**
     * The `gear_tooth_bending_stress` call with uncertain arguments.
     *
     * @param wt wt n (N) with a standard deviation
     * @param b b m (m) with a standard deviation
     * @param m m m (m) with a standard deviation
     * @param y y (no unit) with a standard deviation
     * @param k k (no unit) with a standard deviation
     * @return the result
     */
    fun gearToothBendingStressU(wt: Measured, b: Measured, m: Measured, y: Measured, k: Measured): Uncertain =
        J.gearToothBendingStressU(wt, b, m, y, k)

    /**
     * The `gear_tooth_bending_stress` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun gearToothBendingStressPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.gearToothBendingStressPropagate(inputs, correlation)

    /**
     * `gear_tooth_contact_stress` (SI units).
     *
     * @param wt wt n (N)
     * @param b b m (m)
     * @param d1 d1 m (m)
     * @param d2 d2 m (m)
     * @param pressureAngle pressure angle rad (rad)
     * @param ze ze sqrt pa (Pa sqrt(m))
     * @param k k (no unit)
     * @return the result
     */
    fun gearToothContactStress(wt: Double, b: Double, d1: Double, d2: Double, pressureAngle: Double, ze: Double, k: Double): Double =
        J.gearToothContactStress(wt, b, d1, d2, pressureAngle, ze, k)

    /**
     * The `gear_tooth_contact_stress` call with uncertain arguments.
     *
     * @param wt wt n (N) with a standard deviation
     * @param b b m (m) with a standard deviation
     * @param d1 d1 m (m) with a standard deviation
     * @param d2 d2 m (m) with a standard deviation
     * @param pressureAngle pressure angle rad (rad) with a standard deviation
     * @param ze ze sqrt pa (Pa sqrt(m)) with a standard deviation
     * @param k k (no unit) with a standard deviation
     * @return the result
     */
    fun gearToothContactStressU(wt: Measured, b: Measured, d1: Measured, d2: Measured, pressureAngle: Measured, ze: Measured, k: Measured): Uncertain =
        J.gearToothContactStressU(wt, b, d1, d2, pressureAngle, ze, k)

    /**
     * The `gear_tooth_contact_stress` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun gearToothContactStressPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.gearToothContactStressPropagate(inputs, correlation)

    /**
     * `elastic_coefficient` (SI units).
     *
     * @param e1 e1 pa (Pa)
     * @param nu1 nu1 (no unit)
     * @param e2 e2 pa (Pa)
     * @param nu2 nu2 (no unit)
     * @return the result
     */
    fun elasticCoefficient(e1: Double, nu1: Double, e2: Double, nu2: Double): Double =
        J.elasticCoefficient(e1, nu1, e2, nu2)

    /**
     * The `elastic_coefficient` call with uncertain arguments.
     *
     * @param e1 e1 pa (Pa) with a standard deviation
     * @param nu1 nu1 (no unit) with a standard deviation
     * @param e2 e2 pa (Pa) with a standard deviation
     * @param nu2 nu2 (no unit) with a standard deviation
     * @return the result
     */
    fun elasticCoefficientU(e1: Measured, nu1: Measured, e2: Measured, nu2: Measured): Uncertain =
        J.elasticCoefficientU(e1, nu1, e2, nu2)

    /**
     * The `elastic_coefficient` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun elasticCoefficientPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.elasticCoefficientPropagate(inputs, correlation)

    /**
     * `bearing_equivalent_radial_load` (SI units).
     *
     * @param fr fr n (N)
     * @param fa fa n (N)
     * @param x x (no unit)
     * @param y y (no unit)
     * @param v v (no unit)
     * @return the result
     */
    fun bearingEquivalentRadialLoad(fr: Double, fa: Double, x: Double, y: Double, v: Double): J.BearingEquivalentRadialLoadResult =
        J.bearingEquivalentRadialLoad(fr, fa, x, y, v)

    /**
     * The `bearing_equivalent_radial_load` call with uncertain arguments.
     *
     * @param fr fr n (N) with a standard deviation
     * @param fa fa n (N) with a standard deviation
     * @param x x (no unit) with a standard deviation
     * @param y y (no unit) with a standard deviation
     * @param v v (no unit) with a standard deviation
     * @return the result
     */
    fun bearingEquivalentRadialLoadU(fr: Measured, fa: Measured, x: Measured, y: Measured, v: Measured): Uncertain =
        J.bearingEquivalentRadialLoadU(fr, fa, x, y, v)

    /**
     * The `bearing_equivalent_radial_load` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun bearingEquivalentRadialLoadPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.bearingEquivalentRadialLoadPropagate(inputs, correlation)

    /**
     * `bearing_l10_life` (SI units).
     *
     * @param c10 c10 n (N)
     * @param p p n (N)
     * @param exponent exponent (no unit)
     * @return the result
     */
    fun bearingL10Life(c10: Double, p: Double, exponent: Double): Double =
        J.bearingL10Life(c10, p, exponent)

    /**
     * The `bearing_l10_life` call with uncertain arguments.
     *
     * @param c10 c10 n (N) with a standard deviation
     * @param p p n (N) with a standard deviation
     * @param exponent exponent (no unit) with a standard deviation
     * @return the result
     */
    fun bearingL10LifeU(c10: Measured, p: Measured, exponent: Measured): Uncertain =
        J.bearingL10LifeU(c10, p, exponent)

    /**
     * The `bearing_l10_life` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun bearingL10LifePropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.bearingL10LifePropagate(inputs, correlation)

    /**
     * `bearing_l10_life_with` (SI units).
     *
     * @param settings settings (no unit)
     * @param kind kind (no unit)
     * @param c10 c10 n (N)
     * @param p p n (N)
     * @return the result
     */
    fun bearingL10LifeWith(settings: Settings, kind: Int, c10: Double, p: Double): Double =
        J.bearingL10LifeWith(settings, kind, c10, p)

    /**
     * `bearing_l10_hours` (SI units).
     *
     * @param c10 c10 n (N)
     * @param p p n (N)
     * @param exponent exponent (no unit)
     * @param speedRevPerS speed rev per s (no unit)
     * @return the result
     */
    fun bearingL10Hours(c10: Double, p: Double, exponent: Double, speedRevPerS: Double): Double =
        J.bearingL10Hours(c10, p, exponent, speedRevPerS)

    /**
     * The `bearing_l10_hours` call with uncertain arguments.
     *
     * @param c10 c10 n (N) with a standard deviation
     * @param p p n (N) with a standard deviation
     * @param exponent exponent (no unit) with a standard deviation
     * @param speedRevPerS speed rev per s (no unit) with a standard deviation
     * @return the result
     */
    fun bearingL10HoursU(c10: Measured, p: Measured, exponent: Measured, speedRevPerS: Measured): Uncertain =
        J.bearingL10HoursU(c10, p, exponent, speedRevPerS)

    /**
     * The `bearing_l10_hours` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun bearingL10HoursPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.bearingL10HoursPropagate(inputs, correlation)

    /**
     * `bearing_l10_hours_with` (SI units).
     *
     * @param settings settings (no unit)
     * @param kind kind (no unit)
     * @param c10 c10 n (N)
     * @param p p n (N)
     * @param speedRevPerS speed rev per s (no unit)
     * @return the result
     */
    fun bearingL10HoursWith(settings: Settings, kind: Int, c10: Double, p: Double, speedRevPerS: Double): Double =
        J.bearingL10HoursWith(settings, kind, c10, p, speedRevPerS)

    /**
     * `fatigue_notch_factor` (SI units).
     *
     * @param kt kt (no unit)
     * @param q q (no unit)
     * @return the result
     */
    fun fatigueNotchFactor(kt: Double, q: Double): Double =
        J.fatigueNotchFactor(kt, q)

    /**
     * The `fatigue_notch_factor` call with uncertain arguments.
     *
     * @param kt kt (no unit) with a standard deviation
     * @param q q (no unit) with a standard deviation
     * @return the result
     */
    fun fatigueNotchFactorU(kt: Measured, q: Measured): Uncertain =
        J.fatigueNotchFactorU(kt, q)

    /**
     * The `fatigue_notch_factor` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun fatigueNotchFactorPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.fatigueNotchFactorPropagate(inputs, correlation)

    /**
     * `notch_sensitivity_peterson` (SI units).
     *
     * @param r r m (m)
     * @param a a m (m)
     * @return the result
     */
    fun notchSensitivityPeterson(r: Double, a: Double): Double =
        J.notchSensitivityPeterson(r, a)

    /**
     * The `notch_sensitivity_peterson` call with uncertain arguments.
     *
     * @param r r m (m) with a standard deviation
     * @param a a m (m) with a standard deviation
     * @return the result
     */
    fun notchSensitivityPetersonU(r: Measured, a: Measured): Uncertain =
        J.notchSensitivityPetersonU(r, a)

    /**
     * The `notch_sensitivity_peterson` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun notchSensitivityPetersonPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.notchSensitivityPetersonPropagate(inputs, correlation)

    /**
     * `notch_sensitivity_neuber` (SI units).
     *
     * @param r r m (m)
     * @param rho rho m (m)
     * @return the result
     */
    fun notchSensitivityNeuber(r: Double, rho: Double): Double =
        J.notchSensitivityNeuber(r, rho)

    /**
     * The `notch_sensitivity_neuber` call with uncertain arguments.
     *
     * @param r r m (m) with a standard deviation
     * @param rho rho m (m) with a standard deviation
     * @return the result
     */
    fun notchSensitivityNeuberU(r: Measured, rho: Measured): Uncertain =
        J.notchSensitivityNeuberU(r, rho)

    /**
     * The `notch_sensitivity_neuber` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun notchSensitivityNeuberPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.notchSensitivityNeuberPropagate(inputs, correlation)

    /**
     * `mode_i_stress_intensity` (SI units).
     *
     * @param sigma sigma pa (Pa)
     * @param a a m (m)
     * @param y y (no unit)
     * @return the result
     */
    fun modeIStressIntensity(sigma: Double, a: Double, y: Double): Double =
        J.modeIStressIntensity(sigma, a, y)

    /**
     * The `mode_i_stress_intensity` call with uncertain arguments.
     *
     * @param sigma sigma pa (Pa) with a standard deviation
     * @param a a m (m) with a standard deviation
     * @param y y (no unit) with a standard deviation
     * @return the result
     */
    fun modeIStressIntensityU(sigma: Measured, a: Measured, y: Measured): Uncertain =
        J.modeIStressIntensityU(sigma, a, y)

    /**
     * The `mode_i_stress_intensity` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun modeIStressIntensityPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.modeIStressIntensityPropagate(inputs, correlation)

    /**
     * `critical_crack_length` (SI units).
     *
     * @param kicPaSqrt kic pa sqrt m (m)
     * @param sigma sigma pa (Pa)
     * @param y y (no unit)
     * @return the result
     */
    fun criticalCrackLength(kicPaSqrt: Double, sigma: Double, y: Double): Double =
        J.criticalCrackLength(kicPaSqrt, sigma, y)

    /**
     * The `critical_crack_length` call with uncertain arguments.
     *
     * @param kicPaSqrt kic pa sqrt m (m) with a standard deviation
     * @param sigma sigma pa (Pa) with a standard deviation
     * @param y y (no unit) with a standard deviation
     * @return the result
     */
    fun criticalCrackLengthU(kicPaSqrt: Measured, sigma: Measured, y: Measured): Uncertain =
        J.criticalCrackLengthU(kicPaSqrt, sigma, y)

    /**
     * The `critical_crack_length` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun criticalCrackLengthPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.criticalCrackLengthPropagate(inputs, correlation)

    /**
     * `paris_c_to_si` (SI units).
     *
     * @param c c (no unit)
     * @param m m (no unit)
     * @return the result
     */
    fun parisCToSi(c: Double, m: Double): Double =
        J.parisCToSi(c, m)

    /**
     * The `paris_c_to_si` call with uncertain arguments.
     *
     * @param c c (no unit) with a standard deviation
     * @param m m (no unit) with a standard deviation
     * @return the result
     */
    fun parisCToSiU(c: Measured, m: Measured): Uncertain =
        J.parisCToSiU(c, m)

    /**
     * The `paris_c_to_si` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun parisCToSiPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.parisCToSiPropagate(inputs, correlation)

    /**
     * `paris_cycles` (SI units).
     *
     * @param a0 a0 m (m)
     * @param af af m (m)
     * @param deltaSigma delta sigma pa (Pa)
     * @param y y (no unit)
     * @param c c (no unit)
     * @param m m (no unit)
     * @return the result
     */
    fun parisCycles(a0: Double, af: Double, deltaSigma: Double, y: Double, c: Double, m: Double): Double =
        J.parisCycles(a0, af, deltaSigma, y, c, m)

    /**
     * The `paris_cycles` call with uncertain arguments.
     *
     * @param a0 a0 m (m) with a standard deviation
     * @param af af m (m) with a standard deviation
     * @param deltaSigma delta sigma pa (Pa) with a standard deviation
     * @param y y (no unit) with a standard deviation
     * @param c c (no unit) with a standard deviation
     * @param m m (no unit) with a standard deviation
     * @return the result
     */
    fun parisCyclesU(a0: Measured, af: Measured, deltaSigma: Measured, y: Measured, c: Measured, m: Measured): Uncertain =
        J.parisCyclesU(a0, af, deltaSigma, y, c, m)

    /**
     * The `paris_cycles` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun parisCyclesPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.parisCyclesPropagate(inputs, correlation)

    /**
     * `sines_criterion` (SI units).
     *
     * @param tauOctA tau oct a pa (Pa)
     * @param sigmaHMean sigma h mean pa (Pa)
     * @param alpha alpha (no unit)
     * @param beta beta pa (Pa)
     * @return the result
     */
    fun sinesCriterion(tauOctA: Double, sigmaHMean: Double, alpha: Double, beta: Double): Double =
        J.sinesCriterion(tauOctA, sigmaHMean, alpha, beta)

    /**
     * The `sines_criterion` call with uncertain arguments.
     *
     * @param tauOctA tau oct a pa (Pa) with a standard deviation
     * @param sigmaHMean sigma h mean pa (Pa) with a standard deviation
     * @param alpha alpha (no unit) with a standard deviation
     * @param beta beta pa (Pa) with a standard deviation
     * @return the result
     */
    fun sinesCriterionU(tauOctA: Measured, sigmaHMean: Measured, alpha: Measured, beta: Measured): Uncertain =
        J.sinesCriterionU(tauOctA, sigmaHMean, alpha, beta)

    /**
     * The `sines_criterion` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun sinesCriterionPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.sinesCriterionPropagate(inputs, correlation)

    /**
     * `crossland_criterion` (SI units).
     *
     * @param sqrtJ2A sqrt j2 a pa (Pa)
     * @param sigmaHMax sigma h max pa (Pa)
     * @param alpha alpha (no unit)
     * @param beta beta pa (Pa)
     * @return the result
     */
    fun crosslandCriterion(sqrtJ2A: Double, sigmaHMax: Double, alpha: Double, beta: Double): Double =
        J.crosslandCriterion(sqrtJ2A, sigmaHMax, alpha, beta)

    /**
     * The `crossland_criterion` call with uncertain arguments.
     *
     * @param sqrtJ2A sqrt j2 a pa (Pa) with a standard deviation
     * @param sigmaHMax sigma h max pa (Pa) with a standard deviation
     * @param alpha alpha (no unit) with a standard deviation
     * @param beta beta pa (Pa) with a standard deviation
     * @return the result
     */
    fun crosslandCriterionU(sqrtJ2A: Measured, sigmaHMax: Measured, alpha: Measured, beta: Measured): Uncertain =
        J.crosslandCriterionU(sqrtJ2A, sigmaHMax, alpha, beta)

    /**
     * The `crossland_criterion` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun crosslandCriterionPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.crosslandCriterionPropagate(inputs, correlation)

    /**
     * `sines_beta` (SI units).
     *
     * @param f f pa (Pa)
     * @return the result
     */
    fun sinesBeta(f: Double): Double =
        J.sinesBeta(f)

    /**
     * The `sines_beta` call with uncertain arguments.
     *
     * @param f f pa (Pa) with a standard deviation
     * @return the result
     */
    fun sinesBetaU(f: Measured): Uncertain =
        J.sinesBetaU(f)

    /**
     * The `sines_beta` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun sinesBetaPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.sinesBetaPropagate(inputs, correlation)

    /**
     * `crossland_alpha` (SI units).
     *
     * @param t t pa (Pa)
     * @param f f pa (Pa)
     * @return the result
     */
    fun crosslandAlpha(t: Double, f: Double): Double =
        J.crosslandAlpha(t, f)

    /**
     * The `crossland_alpha` call with uncertain arguments.
     *
     * @param t t pa (Pa) with a standard deviation
     * @param f f pa (Pa) with a standard deviation
     * @return the result
     */
    fun crosslandAlphaU(t: Measured, f: Measured): Uncertain =
        J.crosslandAlphaU(t, f)

    /**
     * The `crossland_alpha` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun crosslandAlphaPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.crosslandAlphaPropagate(inputs, correlation)

    /**
     * `curved_beam_stress` (SI units).
     *
     * @param moment moment n m (N m)
     * @param force force n (N)
     * @param area area m2 (m2)
     * @param rC r c m (m)
     * @param e e m (m)
     * @param rI r i m (m)
     * @param rO r o m (m)
     * @return the result
     */
    fun curvedBeamStress(moment: Double, force: Double, area: Double, rC: Double, e: Double, rI: Double, rO: Double): J.CurvedBeamStressResult =
        J.curvedBeamStress(moment, force, area, rC, e, rI, rO)

    /**
     * `neutral_radius_rectangle` (SI units).
     *
     * @param rI r i m (m)
     * @param h h m (m)
     * @return the result
     */
    fun neutralRadiusRectangle(rI: Double, h: Double): Double =
        J.neutralRadiusRectangle(rI, h)

    /**
     * The `neutral_radius_rectangle` call with uncertain arguments.
     *
     * @param rI r i m (m) with a standard deviation
     * @param h h m (m) with a standard deviation
     * @return the result
     */
    fun neutralRadiusRectangleU(rI: Measured, h: Measured): Uncertain =
        J.neutralRadiusRectangleU(rI, h)

    /**
     * The `neutral_radius_rectangle` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun neutralRadiusRectanglePropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.neutralRadiusRectanglePropagate(inputs, correlation)

    /**
     * `neutral_radius_circle` (SI units).
     *
     * @param rC r c m (m)
     * @param radius radius m (m)
     * @return the result
     */
    fun neutralRadiusCircle(rC: Double, radius: Double): Double =
        J.neutralRadiusCircle(rC, radius)

    /**
     * The `neutral_radius_circle` call with uncertain arguments.
     *
     * @param rC r c m (m) with a standard deviation
     * @param radius radius m (m) with a standard deviation
     * @return the result
     */
    fun neutralRadiusCircleU(rC: Measured, radius: Measured): Uncertain =
        J.neutralRadiusCircleU(rC, radius)

    /**
     * The `neutral_radius_circle` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun neutralRadiusCirclePropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.neutralRadiusCirclePropagate(inputs, correlation)

    /**
     * `neutral_radius_trapezoid` (SI units).
     *
     * @param rI r i m (m)
     * @param h h m (m)
     * @param bI b i m (m)
     * @param bO b o m (m)
     * @return the result
     */
    fun neutralRadiusTrapezoid(rI: Double, h: Double, bI: Double, bO: Double): Double =
        J.neutralRadiusTrapezoid(rI, h, bI, bO)

    /**
     * The `neutral_radius_trapezoid` call with uncertain arguments.
     *
     * @param rI r i m (m) with a standard deviation
     * @param h h m (m) with a standard deviation
     * @param bI b i m (m) with a standard deviation
     * @param bO b o m (m) with a standard deviation
     * @return the result
     */
    fun neutralRadiusTrapezoidU(rI: Measured, h: Measured, bI: Measured, bO: Measured): Uncertain =
        J.neutralRadiusTrapezoidU(rI, h, bI, bO)

    /**
     * The `neutral_radius_trapezoid` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun neutralRadiusTrapezoidPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.neutralRadiusTrapezoidPropagate(inputs, correlation)

    /**
     * `neutral_radius_t_section` (SI units).
     *
     * @param rI r i m (m)
     * @param flangeWidth flange width m (m)
     * @param flangeThickness flange thickness m (m)
     * @param webThickness web thickness m (m)
     * @param webHeight web height m (m)
     * @return the result
     */
    fun neutralRadiusTSection(rI: Double, flangeWidth: Double, flangeThickness: Double, webThickness: Double, webHeight: Double): Double =
        J.neutralRadiusTSection(rI, flangeWidth, flangeThickness, webThickness, webHeight)

    /**
     * The `neutral_radius_t_section` call with uncertain arguments.
     *
     * @param rI r i m (m) with a standard deviation
     * @param flangeWidth flange width m (m) with a standard deviation
     * @param flangeThickness flange thickness m (m) with a standard deviation
     * @param webThickness web thickness m (m) with a standard deviation
     * @param webHeight web height m (m) with a standard deviation
     * @return the result
     */
    fun neutralRadiusTSectionU(rI: Measured, flangeWidth: Measured, flangeThickness: Measured, webThickness: Measured, webHeight: Measured): Uncertain =
        J.neutralRadiusTSectionU(rI, flangeWidth, flangeThickness, webThickness, webHeight)

    /**
     * The `neutral_radius_t_section` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun neutralRadiusTSectionPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.neutralRadiusTSectionPropagate(inputs, correlation)

    /**
     * `curved_beam_eccentricity_rectangle` (SI units).
     *
     * @param rI r i m (m)
     * @param h h m (m)
     * @return the result
     */
    fun curvedBeamEccentricityRectangle(rI: Double, h: Double): Double =
        J.curvedBeamEccentricityRectangle(rI, h)

    /**
     * The `curved_beam_eccentricity_rectangle` call with uncertain arguments.
     *
     * @param rI r i m (m) with a standard deviation
     * @param h h m (m) with a standard deviation
     * @return the result
     */
    fun curvedBeamEccentricityRectangleU(rI: Measured, h: Measured): Uncertain =
        J.curvedBeamEccentricityRectangleU(rI, h)

    /**
     * The `curved_beam_eccentricity_rectangle` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun curvedBeamEccentricityRectanglePropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.curvedBeamEccentricityRectanglePropagate(inputs, correlation)

    /**
     * `curved_beam_eccentricity_circle` (SI units).
     *
     * @param rC r c m (m)
     * @param radius radius m (m)
     * @return the result
     */
    fun curvedBeamEccentricityCircle(rC: Double, radius: Double): Double =
        J.curvedBeamEccentricityCircle(rC, radius)

    /**
     * The `curved_beam_eccentricity_circle` call with uncertain arguments.
     *
     * @param rC r c m (m) with a standard deviation
     * @param radius radius m (m) with a standard deviation
     * @return the result
     */
    fun curvedBeamEccentricityCircleU(rC: Measured, radius: Measured): Uncertain =
        J.curvedBeamEccentricityCircleU(rC, radius)

    /**
     * The `curved_beam_eccentricity_circle` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun curvedBeamEccentricityCirclePropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.curvedBeamEccentricityCirclePropagate(inputs, correlation)

    /**
     * `interference_fit_pressure` (SI units).
     *
     * @param delta delta m (m)
     * @param r r m (m)
     * @param rI r i m (m)
     * @param rO r o m (m)
     * @param eI e i pa (Pa)
     * @param nuI nu i (no unit)
     * @param eO e o pa (Pa)
     * @param nuO nu o (no unit)
     * @return the result
     */
    fun interferenceFitPressure(delta: Double, r: Double, rI: Double, rO: Double, eI: Double, nuI: Double, eO: Double, nuO: Double): Double =
        J.interferenceFitPressure(delta, r, rI, rO, eI, nuI, eO, nuO)

    /**
     * The `interference_fit_pressure` call with uncertain arguments.
     *
     * @param delta delta m (m) with a standard deviation
     * @param r r m (m) with a standard deviation
     * @param rI r i m (m) with a standard deviation
     * @param rO r o m (m) with a standard deviation
     * @param eI e i pa (Pa) with a standard deviation
     * @param nuI nu i (no unit) with a standard deviation
     * @param eO e o pa (Pa) with a standard deviation
     * @param nuO nu o (no unit) with a standard deviation
     * @return the result
     */
    fun interferenceFitPressureU(delta: Measured, r: Measured, rI: Measured, rO: Measured, eI: Measured, nuI: Measured, eO: Measured, nuO: Measured): Uncertain =
        J.interferenceFitPressureU(delta, r, rI, rO, eI, nuI, eO, nuO)

    /**
     * The `interference_fit_pressure` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun interferenceFitPressurePropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.interferenceFitPressurePropagate(inputs, correlation)

    /**
     * `interference_fit_stresses` (SI units).
     *
     * @param delta delta m (m)
     * @param r r m (m)
     * @param rI r i m (m)
     * @param rO r o m (m)
     * @param eI e i pa (Pa)
     * @param nuI nu i (no unit)
     * @param eO e o pa (Pa)
     * @param nuO nu o (no unit)
     * @return the result
     */
    fun interferenceFitStresses(delta: Double, r: Double, rI: Double, rO: Double, eI: Double, nuI: Double, eO: Double, nuO: Double): J.InterferenceFitStressesResult =
        J.interferenceFitStresses(delta, r, rI, rO, eI, nuI, eO, nuO)

    /**
     * `interference_fit_capacity` (SI units).
     *
     * @param pressure pressure pa (Pa)
     * @param mu mu (no unit)
     * @param r r m (m)
     * @param length length m (m)
     * @return the result
     */
    fun interferenceFitCapacity(pressure: Double, mu: Double, r: Double, length: Double): J.InterferenceFitCapacityResult =
        J.interferenceFitCapacity(pressure, mu, r, length)

    /**
     * `fillet_weld_group_stress` (SI units).
     *
     * @param welds welds (no unit)
     * @param fx fx n (N)
     * @param fy fy n (N)
     * @param fz fz n (N)
     * @param mx mx n m (N m)
     * @param my my n m (N m)
     * @param torsion torsion n m (N m)
     * @return the result
     */
    fun filletWeldGroupStress(welds: Array<Weld>, fx: Double, fy: Double, fz: Double, mx: Double, my: Double, torsion: Double): J.FilletWeldGroupStressResult =
        J.filletWeldGroupStress(welds, fx, fy, fz, mx, my, torsion)

    /**
     * `power_screw_raise_torque` (SI units).
     *
     * @param force force n (N)
     * @param d d m (m)
     * @param lead lead m (m)
     * @param mu mu (no unit)
     * @param alpha alpha rad (rad)
     * @param collarMu collar mu (no unit)
     * @param collarD collar d m (m)
     * @return the result
     */
    fun powerScrewRaiseTorque(force: Double, d: Double, lead: Double, mu: Double, alpha: Double, collarMu: Double, collarD: Double): Double =
        J.powerScrewRaiseTorque(force, d, lead, mu, alpha, collarMu, collarD)

    /**
     * The `power_screw_raise_torque` call with uncertain arguments.
     *
     * @param force force n (N) with a standard deviation
     * @param d d m (m) with a standard deviation
     * @param lead lead m (m) with a standard deviation
     * @param mu mu (no unit) with a standard deviation
     * @param alpha alpha rad (rad) with a standard deviation
     * @param collarMu collar mu (no unit) with a standard deviation
     * @param collarD collar d m (m) with a standard deviation
     * @return the result
     */
    fun powerScrewRaiseTorqueU(force: Measured, d: Measured, lead: Measured, mu: Measured, alpha: Measured, collarMu: Measured, collarD: Measured): Uncertain =
        J.powerScrewRaiseTorqueU(force, d, lead, mu, alpha, collarMu, collarD)

    /**
     * The `power_screw_raise_torque` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun powerScrewRaiseTorquePropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.powerScrewRaiseTorquePropagate(inputs, correlation)

    /**
     * `power_screw_lower_torque` (SI units).
     *
     * @param force force n (N)
     * @param d d m (m)
     * @param lead lead m (m)
     * @param mu mu (no unit)
     * @param alpha alpha rad (rad)
     * @param collarMu collar mu (no unit)
     * @param collarD collar d m (m)
     * @return the result
     */
    fun powerScrewLowerTorque(force: Double, d: Double, lead: Double, mu: Double, alpha: Double, collarMu: Double, collarD: Double): Double =
        J.powerScrewLowerTorque(force, d, lead, mu, alpha, collarMu, collarD)

    /**
     * The `power_screw_lower_torque` call with uncertain arguments.
     *
     * @param force force n (N) with a standard deviation
     * @param d d m (m) with a standard deviation
     * @param lead lead m (m) with a standard deviation
     * @param mu mu (no unit) with a standard deviation
     * @param alpha alpha rad (rad) with a standard deviation
     * @param collarMu collar mu (no unit) with a standard deviation
     * @param collarD collar d m (m) with a standard deviation
     * @return the result
     */
    fun powerScrewLowerTorqueU(force: Measured, d: Measured, lead: Measured, mu: Measured, alpha: Measured, collarMu: Measured, collarD: Measured): Uncertain =
        J.powerScrewLowerTorqueU(force, d, lead, mu, alpha, collarMu, collarD)

    /**
     * The `power_screw_lower_torque` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun powerScrewLowerTorquePropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.powerScrewLowerTorquePropagate(inputs, correlation)

    /**
     * `power_screw_efficiency` (SI units).
     *
     * @param force force n (N)
     * @param lead lead m (m)
     * @param torque torque n m (N m)
     * @return the result
     */
    fun powerScrewEfficiency(force: Double, lead: Double, torque: Double): Double =
        J.powerScrewEfficiency(force, lead, torque)

    /**
     * The `power_screw_efficiency` call with uncertain arguments.
     *
     * @param force force n (N) with a standard deviation
     * @param lead lead m (m) with a standard deviation
     * @param torque torque n m (N m) with a standard deviation
     * @return the result
     */
    fun powerScrewEfficiencyU(force: Measured, lead: Measured, torque: Measured): Uncertain =
        J.powerScrewEfficiencyU(force, lead, torque)

    /**
     * The `power_screw_efficiency` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun powerScrewEfficiencyPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.powerScrewEfficiencyPropagate(inputs, correlation)

    /**
     * `power_screw_self_locking` (SI units).
     *
     * @param d d m (m)
     * @param lead lead m (m)
     * @param mu mu (no unit)
     * @param alpha alpha rad (rad)
     * @return the result
     */
    fun powerScrewSelfLocking(d: Double, lead: Double, mu: Double, alpha: Double): J.PowerScrewSelfLockingResult =
        J.powerScrewSelfLocking(d, lead, mu, alpha)

    /**
     * `clutch_torque_uniform_wear` (SI units).
     *
     * @param faces faces (no unit)
     * @param mu mu (no unit)
     * @param force force n (N)
     * @param rI r i m (m)
     * @param rO r o m (m)
     * @return the result
     */
    fun clutchTorqueUniformWear(faces: Double, mu: Double, force: Double, rI: Double, rO: Double): Double =
        J.clutchTorqueUniformWear(faces, mu, force, rI, rO)

    /**
     * The `clutch_torque_uniform_wear` call with uncertain arguments.
     *
     * @param faces faces (no unit) with a standard deviation
     * @param mu mu (no unit) with a standard deviation
     * @param force force n (N) with a standard deviation
     * @param rI r i m (m) with a standard deviation
     * @param rO r o m (m) with a standard deviation
     * @return the result
     */
    fun clutchTorqueUniformWearU(faces: Measured, mu: Measured, force: Measured, rI: Measured, rO: Measured): Uncertain =
        J.clutchTorqueUniformWearU(faces, mu, force, rI, rO)

    /**
     * The `clutch_torque_uniform_wear` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun clutchTorqueUniformWearPropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.clutchTorqueUniformWearPropagate(inputs, correlation)

    /**
     * `clutch_torque_uniform_pressure` (SI units).
     *
     * @param faces faces (no unit)
     * @param mu mu (no unit)
     * @param force force n (N)
     * @param rI r i m (m)
     * @param rO r o m (m)
     * @return the result
     */
    fun clutchTorqueUniformPressure(faces: Double, mu: Double, force: Double, rI: Double, rO: Double): Double =
        J.clutchTorqueUniformPressure(faces, mu, force, rI, rO)

    /**
     * The `clutch_torque_uniform_pressure` call with uncertain arguments.
     *
     * @param faces faces (no unit) with a standard deviation
     * @param mu mu (no unit) with a standard deviation
     * @param force force n (N) with a standard deviation
     * @param rI r i m (m) with a standard deviation
     * @param rO r o m (m) with a standard deviation
     * @return the result
     */
    fun clutchTorqueUniformPressureU(faces: Measured, mu: Measured, force: Measured, rI: Measured, rO: Measured): Uncertain =
        J.clutchTorqueUniformPressureU(faces, mu, force, rI, rO)

    /**
     * The `clutch_torque_uniform_pressure` call with uncertain arguments and a correlation.
     *
     * @param inputs the arguments in the order of the call, each with a standard deviation
     * @param correlation a square matrix, or null for no correlation
     * @return the result
     */
    fun clutchTorqueUniformPressurePropagate(inputs: Array<Measured>, correlation: Array<DoubleArray>? = null): Propagated =
        J.clutchTorqueUniformPressurePropagate(inputs, correlation)

    /**
     * `octahedral_shear_stress_batch` (SI units).
     *
     * @param s1 s1 pa (Pa)
     * @param s2 s2 pa (Pa)
     * @param s3 s3 pa (Pa)
     * @return the result
     */
    fun octahedralShearStressBatch(s1: DoubleArray, s2: DoubleArray, s3: DoubleArray): BatchResult =
        J.octahedralShearStressBatch(s1, s2, s3)

    /**
     * `tresca_stress_batch` (SI units).
     *
     * @param s1 s1 pa (Pa)
     * @param s2 s2 pa (Pa)
     * @param s3 s3 pa (Pa)
     * @return the result
     */
    fun trescaStressBatch(s1: DoubleArray, s2: DoubleArray, s3: DoubleArray): BatchResult =
        J.trescaStressBatch(s1, s2, s3)

    /**
     * `helical_spring_stress_batch` (SI units).
     *
     * @param force force n (N)
     * @param dMean d mean m (m)
     * @param d d m (m)
     * @return the result
     */
    fun helicalSpringStressBatch(force: DoubleArray, dMean: DoubleArray, d: DoubleArray): BatchResult =
        J.helicalSpringStressBatch(force, dMean, d)

    /**
     * `helical_spring_rate_batch` (SI units).
     *
     * @param g g pa (Pa)
     * @param d d m (m)
     * @param dMean d mean m (m)
     * @param na na (no unit)
     * @return the result
     */
    fun helicalSpringRateBatch(g: DoubleArray, d: DoubleArray, dMean: DoubleArray, na: DoubleArray): BatchResult =
        J.helicalSpringRateBatch(g, d, dMean, na)

    /**
     * `bolt_torque_batch` (SI units).
     *
     * @param k k (no unit)
     * @param d d m (m)
     * @param force force n (N)
     * @return the result
     */
    fun boltTorqueBatch(k: DoubleArray, d: DoubleArray, force: DoubleArray): BatchResult =
        J.boltTorqueBatch(k, d, force)

    /**
     * `gear_tooth_bending_stress_batch` (SI units).
     *
     * @param wt wt n (N)
     * @param b b m (m)
     * @param m m m (m)
     * @param y y (no unit)
     * @param k k (no unit)
     * @return the result
     */
    fun gearToothBendingStressBatch(wt: DoubleArray, b: DoubleArray, m: DoubleArray, y: DoubleArray, k: DoubleArray): BatchResult =
        J.gearToothBendingStressBatch(wt, b, m, y, k)

    /**
     * `endurance_limit_estimate_batch` (SI units).
     *
     * @param settings settings (no unit)
     * @param sut sut pa (Pa)
     * @return the result
     */
    fun enduranceLimitEstimateBatch(settings: Settings, sut: DoubleArray): BatchResult =
        J.enduranceLimitEstimateBatch(settings, sut)

}
