<?php
// DO NOT EDIT: written by tools/gen_php.py from capi/include/ricemath_machdesign.h.

declare(strict_types=1);

namespace RiceMath\Machdesign;

use FFI;

/** The functions of machine design: one static method for each function of the C library. */
final class Machdesign
{
    public const END_PLAIN = 0;
    public const END_PLAIN_GROUND = 1;
    public const END_SQUARED = 2;
    public const END_SQUARED_GROUND = 3;
    public const HOLD_BOTH_HELD = 0;
    public const HOLD_ONE_FREE = 1;
    public const BEARING_BALL = 0;
    public const BEARING_ROLLER = 1;

    /**
     * Stresses on axes turned by `theta_rad` (plain call).
     *
     * @return StressTransform2dResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function stressTransform2d(float $sigmaX, float $sigmaY, float $tauXy, float $theta): StressTransform2dResult
    {
        $detail = Native::detail();
        $outSigmaX = Native::ffi()->new('double[1]');
        $outSigmaY = Native::ffi()->new('double[1]');
        $outTau = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_stress_transform_2d($sigmaX, $sigmaY, $tauXy, $theta, $outSigmaX, $outSigmaY, $outTau, FFI::addr($detail));
        Native::check($status, $detail);
        return new StressTransform2dResult(sigmaX: $outSigmaX[0], sigmaY: $outSigmaY[0], tau: $outTau[0]);
    }

    /**
     * Mohr circle of a plane stress state (plain call).
     *
     * @return MohrCircle2dResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function mohrCircle2d(float $sigmaX, float $sigmaY, float $tauXy): MohrCircle2dResult
    {
        $detail = Native::detail();
        $outCentre = Native::ffi()->new('double[1]');
        $outRadius = Native::ffi()->new('double[1]');
        $outSigma1 = Native::ffi()->new('double[1]');
        $outSigma2 = Native::ffi()->new('double[1]');
        $outTauMax = Native::ffi()->new('double[1]');
        $outThetaP = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_mohr_circle_2d($sigmaX, $sigmaY, $tauXy, $outCentre, $outRadius, $outSigma1, $outSigma2, $outTauMax, $outThetaP, FFI::addr($detail));
        Native::check($status, $detail);
        return new MohrCircle2dResult(centre: $outCentre[0], radius: $outRadius[0], sigma1: $outSigma1[0], sigma2: $outSigma2[0], tauMax: $outTauMax[0], thetaP: $outThetaP[0]);
    }

    /**
     * The three invariants of a stress tensor (plain call).
     *
     * @return StressInvariants3dResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function stressInvariants3d(float $sigmaXx, float $sigmaYy, float $sigmaZz, float $sigmaXy, float $sigmaYz, float $sigmaZx): StressInvariants3dResult
    {
        $detail = Native::detail();
        $outI1 = Native::ffi()->new('double[1]');
        $outI2 = Native::ffi()->new('double[1]');
        $outI3 = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_stress_invariants_3d($sigmaXx, $sigmaYy, $sigmaZz, $sigmaXy, $sigmaYz, $sigmaZx, $outI1, $outI2, $outI3, FFI::addr($detail));
        Native::check($status, $detail);
        return new StressInvariants3dResult(i1: $outI1[0], i2: $outI2[0], i3: $outI3[0]);
    }

    /**
     * Principal stresses, largest first (plain call).
     *
     * @return PrincipalStresses3dResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function principalStresses3d(float $sigmaXx, float $sigmaYy, float $sigmaZz, float $sigmaXy, float $sigmaYz, float $sigmaZx): PrincipalStresses3dResult
    {
        $detail = Native::detail();
        $outSigma1 = Native::ffi()->new('double[1]');
        $outSigma2 = Native::ffi()->new('double[1]');
        $outSigma3 = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_principal_stresses_3d($sigmaXx, $sigmaYy, $sigmaZz, $sigmaXy, $sigmaYz, $sigmaZx, $outSigma1, $outSigma2, $outSigma3, FFI::addr($detail));
        Native::check($status, $detail);
        return new PrincipalStresses3dResult(sigma1: $outSigma1[0], sigma2: $outSigma2[0], sigma3: $outSigma3[0]);
    }

    /**
     * Octahedral shear stress (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function octahedralShearStress(float $s1, float $s2, float $s3): float
    {
        $detail = Native::detail();
        $outTau = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_octahedral_shear_stress($s1, $s2, $s3, $outTau, FFI::addr($detail));
        Native::check($status, $detail);
        return $outTau[0];
    }

    /**
     * Von Mises stress (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function vonMisesStress(float $sigmaXx, float $sigmaYy, float $sigmaZz, float $sigmaXy, float $sigmaYz, float $sigmaZx): float
    {
        $detail = Native::detail();
        $outSigma = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_von_mises_stress($sigmaXx, $sigmaYy, $sigmaZz, $sigmaXy, $sigmaYz, $sigmaZx, $outSigma, FFI::addr($detail));
        Native::check($status, $detail);
        return $outSigma[0];
    }

    /**
     * Tresca stress (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function trescaStress(float $s1, float $s2, float $s3): float
    {
        $detail = Native::detail();
        $outSigma = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_tresca_stress($s1, $s2, $s3, $outSigma, FFI::addr($detail));
        Native::check($status, $detail);
        return $outSigma[0];
    }

    /**
     * Von Mises safety factor; `out_no_load` is 1 when the stress is 0 (the factor is then infinity).
     *
     * @return VonMisesSafetyFactorResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function vonMisesSafetyFactor(float $sigmaXx, float $sigmaYy, float $sigmaZz, float $sigmaXy, float $sigmaYz, float $sigmaZx, float $sy): VonMisesSafetyFactorResult
    {
        $detail = Native::detail();
        $outSafetyFactor = Native::ffi()->new('double[1]');
        $outNoLoad = Native::ffi()->new('int32_t[1]');
        $status = Native::ffi()->rm_machdesign_von_mises_safety_factor($sigmaXx, $sigmaYy, $sigmaZz, $sigmaXy, $sigmaYz, $sigmaZx, $sy, $outSafetyFactor, $outNoLoad, FFI::addr($detail));
        Native::check($status, $detail);
        return new VonMisesSafetyFactorResult(safetyFactor: $outSafetyFactor[0], noLoad: $outNoLoad[0] !== 0);
    }

    /**
     * Tresca safety factor; `out_no_load` is 1 when the stress is 0.
     *
     * @return TrescaSafetyFactorResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function trescaSafetyFactor(float $s1, float $s2, float $s3, float $sy): TrescaSafetyFactorResult
    {
        $detail = Native::detail();
        $outSafetyFactor = Native::ffi()->new('double[1]');
        $outNoLoad = Native::ffi()->new('int32_t[1]');
        $status = Native::ffi()->rm_machdesign_tresca_safety_factor($s1, $s2, $s3, $sy, $outSafetyFactor, $outNoLoad, FFI::addr($detail));
        Native::check($status, $detail);
        return new TrescaSafetyFactorResult(safetyFactor: $outSafetyFactor[0], noLoad: $outNoLoad[0] !== 0);
    }

    /**
     * Safety factor of the maximum normal stress theory; `out_no_load` is 1 when the stress is 0.
     *
     * @return MaxNormalStressSafetyFactorResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function maxNormalStressSafetyFactor(float $s1, float $s3, float $sut, float $suc): MaxNormalStressSafetyFactorResult
    {
        $detail = Native::detail();
        $outSafetyFactor = Native::ffi()->new('double[1]');
        $outNoLoad = Native::ffi()->new('int32_t[1]');
        $status = Native::ffi()->rm_machdesign_max_normal_stress_safety_factor($s1, $s3, $sut, $suc, $outSafetyFactor, $outNoLoad, FFI::addr($detail));
        Native::check($status, $detail);
        return new MaxNormalStressSafetyFactorResult(safetyFactor: $outSafetyFactor[0], noLoad: $outNoLoad[0] !== 0);
    }

    /**
     * Safety factor of the Coulomb-Mohr theory; `out_no_load` is 1 when the stress is 0.
     *
     * @return CoulombMohrSafetyFactorResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function coulombMohrSafetyFactor(float $s1, float $s3, float $sut, float $suc): CoulombMohrSafetyFactorResult
    {
        $detail = Native::detail();
        $outSafetyFactor = Native::ffi()->new('double[1]');
        $outNoLoad = Native::ffi()->new('int32_t[1]');
        $status = Native::ffi()->rm_machdesign_coulomb_mohr_safety_factor($s1, $s3, $sut, $suc, $outSafetyFactor, $outNoLoad, FFI::addr($detail));
        Native::check($status, $detail);
        return new CoulombMohrSafetyFactorResult(safetyFactor: $outSafetyFactor[0], noLoad: $outNoLoad[0] !== 0);
    }

    /**
     * Safety factor of the modified Mohr theory; `out_no_load` is 1 when the stress is 0.
     *
     * @return ModifiedMohrSafetyFactorResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function modifiedMohrSafetyFactor(float $s1, float $s3, float $sut, float $suc): ModifiedMohrSafetyFactorResult
    {
        $detail = Native::detail();
        $outSafetyFactor = Native::ffi()->new('double[1]');
        $outNoLoad = Native::ffi()->new('int32_t[1]');
        $status = Native::ffi()->rm_machdesign_modified_mohr_safety_factor($s1, $s3, $sut, $suc, $outSafetyFactor, $outNoLoad, FFI::addr($detail));
        Native::check($status, $detail);
        return new ModifiedMohrSafetyFactorResult(safetyFactor: $outSafetyFactor[0], noLoad: $outNoLoad[0] !== 0);
    }

    /**
     * Estimate of the endurance limit of a test bar (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function enduranceLimitEstimate(float $sut): float
    {
        $detail = Native::detail();
        $outSePrime = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_endurance_limit_estimate($sut, $outSePrime, FFI::addr($detail));
        Native::check($status, $detail);
        return $outSePrime[0];
    }

    /**
     * Estimate of the endurance limit of a test bar, with a settings block.
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function enduranceLimitEstimateWith(Settings $settings, float $sut): float
    {
        $detail = Native::detail();
        $outSePrime = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_endurance_limit_estimate_with($settings->block(), $sut, $outSePrime, FFI::addr($detail));
        Native::check($status, $detail);
        return $outSePrime[0];
    }

    /**
     * Size factor of a named set (`nasa_rp1123`); an unknown key gives RM_MACHDESIGN_CONFIG_UNKNOWN_SET.
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function sizeFactor(string $setKey, float $diameter): float
    {
        $detail = Native::detail();
        $setKeyC = Native::bytes($setKey);
        $outKb = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_size_factor($setKeyC, strlen($setKey), $diameter, $outKb, FFI::addr($detail));
        Native::check($status, $detail);
        return $outKb[0];
    }

    /**
     * Surface factor with the coefficients `a` and `b` (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function surfaceFactor(float $sut, float $a, float $b): float
    {
        $detail = Native::detail();
        $outKa = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_surface_factor($sut, $a, $b, $outKa, FFI::addr($detail));
        Native::check($status, $detail);
        return $outKa[0];
    }

    /**
     * Endurance limit with the Marin factors; a null factor is not used. `out_used` has 6 entries.
     *
     * @return MarinEnduranceLimitResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function marinEnduranceLimit(float $sePrime, ?float $surface, ?float $size, ?float $load, ?float $temperature, ?float $reliability, ?float $miscellaneous): MarinEnduranceLimitResult
    {
        $detail = Native::detail();
        $surfaceC = Native::optional($surface);
        $sizeC = Native::optional($size);
        $loadC = Native::optional($load);
        $temperatureC = Native::optional($temperature);
        $reliabilityC = Native::optional($reliability);
        $miscellaneousC = Native::optional($miscellaneous);
        $outSe = Native::ffi()->new('double[1]');
        $outUsed = Native::ffi()->new('int32_t[6]');
        $status = Native::ffi()->rm_machdesign_marin_endurance_limit($sePrime, $surfaceC, $sizeC, $loadC, $temperatureC, $reliabilityC, $miscellaneousC, $outSe, $outUsed, FFI::addr($detail));
        Native::check($status, $detail);
        return new MarinEnduranceLimitResult(se: $outSe[0], used: Native::flags($outUsed, 6));
    }

    /**
     * Fatigue strength at `cycles` (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function basquinStrength(float $cycles, float $sut, float $se, float $f): float
    {
        $detail = Native::detail();
        $outStrength = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_basquin_strength($cycles, $sut, $se, $f, $outStrength, FFI::addr($detail));
        Native::check($status, $detail);
        return $outStrength[0];
    }

    /**
     * Cycles to failure; `out_no_failure` is 1 when no failure is expected (cycles are then infinity).
     *
     * @return BasquinCyclesResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function basquinCycles(float $saReversed, float $sut, float $se, float $f): BasquinCyclesResult
    {
        $detail = Native::detail();
        $outCycles = Native::ffi()->new('double[1]');
        $outNoFailure = Native::ffi()->new('int32_t[1]');
        $status = Native::ffi()->rm_machdesign_basquin_cycles($saReversed, $sut, $se, $f, $outCycles, $outNoFailure, FFI::addr($detail));
        Native::check($status, $detail);
        return new BasquinCyclesResult(cycles: $outCycles[0], noFailure: $outNoFailure[0] !== 0);
    }

    /**
     * Safety factor of the modified Goodman line; `out_no_load` is 1 when the stress is 0.
     *
     * @return ModifiedGoodmanResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function modifiedGoodman(float $sa, float $sm, float $se, float $sut): ModifiedGoodmanResult
    {
        $detail = Native::detail();
        $outSafetyFactor = Native::ffi()->new('double[1]');
        $outNoLoad = Native::ffi()->new('int32_t[1]');
        $status = Native::ffi()->rm_machdesign_modified_goodman($sa, $sm, $se, $sut, $outSafetyFactor, $outNoLoad, FFI::addr($detail));
        Native::check($status, $detail);
        return new ModifiedGoodmanResult(safetyFactor: $outSafetyFactor[0], noLoad: $outNoLoad[0] !== 0);
    }

    /**
     * Safety factor of the Soderberg line; `out_no_load` is 1 when the stress is 0.
     *
     * @return SoderbergResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function soderberg(float $sa, float $sm, float $se, float $sy): SoderbergResult
    {
        $detail = Native::detail();
        $outSafetyFactor = Native::ffi()->new('double[1]');
        $outNoLoad = Native::ffi()->new('int32_t[1]');
        $status = Native::ffi()->rm_machdesign_soderberg($sa, $sm, $se, $sy, $outSafetyFactor, $outNoLoad, FFI::addr($detail));
        Native::check($status, $detail);
        return new SoderbergResult(safetyFactor: $outSafetyFactor[0], noLoad: $outNoLoad[0] !== 0);
    }

    /**
     * Safety factor of the Gerber line; `out_no_load` is 1 when the stress is 0.
     *
     * @return GerberResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function gerber(float $sa, float $sm, float $se, float $sut): GerberResult
    {
        $detail = Native::detail();
        $outSafetyFactor = Native::ffi()->new('double[1]');
        $outNoLoad = Native::ffi()->new('int32_t[1]');
        $status = Native::ffi()->rm_machdesign_gerber($sa, $sm, $se, $sut, $outSafetyFactor, $outNoLoad, FFI::addr($detail));
        Native::check($status, $detail);
        return new GerberResult(safetyFactor: $outSafetyFactor[0], noLoad: $outNoLoad[0] !== 0);
    }

    /**
     * Safety factor of the elliptic line; `out_no_load` is 1 when the stress is 0.
     *
     * @return EllipticResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function elliptic(float $sa, float $sm, float $se, float $sy): EllipticResult
    {
        $detail = Native::detail();
        $outSafetyFactor = Native::ffi()->new('double[1]');
        $outNoLoad = Native::ffi()->new('int32_t[1]');
        $status = Native::ffi()->rm_machdesign_elliptic($sa, $sm, $se, $sy, $outSafetyFactor, $outNoLoad, FFI::addr($detail));
        Native::check($status, $detail);
        return new EllipticResult(safetyFactor: $outSafetyFactor[0], noLoad: $outNoLoad[0] !== 0);
    }

    /**
     * Safety factor against first-cycle yield; `out_no_load` is 1 when the stress is 0.
     *
     * @return LangerFirstCycleResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function langerFirstCycle(float $sa, float $sm, float $sy): LangerFirstCycleResult
    {
        $detail = Native::detail();
        $outSafetyFactor = Native::ffi()->new('double[1]');
        $outNoLoad = Native::ffi()->new('int32_t[1]');
        $status = Native::ffi()->rm_machdesign_langer_first_cycle($sa, $sm, $sy, $outSafetyFactor, $outNoLoad, FFI::addr($detail));
        Native::check($status, $detail);
        return new LangerFirstCycleResult(safetyFactor: $outSafetyFactor[0], noLoad: $outNoLoad[0] !== 0);
    }

    /**
     * Palmgren-Miner damage sum of the cycles `applied` and `to_failure` (plain call).
     *
     * @param list<float> $applied
     * @param list<float> $toFailure
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function palmgrenMinerDamage(array $applied, array $toFailure): float
    {
        $detail = Native::detail();
        $appliedC = Native::doubles($applied);
        $appliedLenC = Native::sameLength(['applied' => $applied]);
        $toFailureC = Native::doubles($toFailure);
        $toFailureLenC = Native::sameLength(['toFailure' => $toFailure]);
        $outDamage = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_palmgren_miner_damage($appliedC, $appliedLenC, $toFailureC, $toFailureLenC, $outDamage, FFI::addr($detail));
        Native::check($status, $detail);
        return $outDamage[0];
    }

    /**
     * Hertz contact of two spheres; a null diameter is a flat plane.
     *
     * @return HertzSphereContactResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function hertzSphereContact(float $force, float $e1, float $nu1, ?float $d1, float $e2, float $nu2, ?float $d2): HertzSphereContactResult
    {
        $detail = Native::detail();
        $d1C = Native::optional($d1);
        $d2C = Native::optional($d2);
        $outA = Native::ffi()->new('double[1]');
        $outPMax = Native::ffi()->new('double[1]');
        $outApproach = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_hertz_sphere_contact($force, $e1, $nu1, $d1C, $e2, $nu2, $d2C, $outA, $outPMax, $outApproach, FFI::addr($detail));
        Native::check($status, $detail);
        return new HertzSphereContactResult(a: $outA[0], pMax: $outPMax[0], approach: $outApproach[0]);
    }

    /**
     * Hertz contact of two parallel cylinders; a null diameter is a flat plane.
     *
     * @return HertzCylinderContactResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function hertzCylinderContact(float $force, float $e1, float $nu1, ?float $d1, float $e2, float $nu2, ?float $d2, float $length): HertzCylinderContactResult
    {
        $detail = Native::detail();
        $d1C = Native::optional($d1);
        $d2C = Native::optional($d2);
        $outB = Native::ffi()->new('double[1]');
        $outPMax = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_hertz_cylinder_contact($force, $e1, $nu1, $d1C, $e2, $nu2, $d2C, $length, $outB, $outPMax, FFI::addr($detail));
        Native::check($status, $detail);
        return new HertzCylinderContactResult(b: $outB[0], pMax: $outPMax[0]);
    }

    /**
     * Stiffness of the bolt in N/m (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function boltStiffness(float $ad, float $at, float $e, float $lT, float $lD): float
    {
        $detail = Native::detail();
        $outKb = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_bolt_stiffness($ad, $at, $e, $lT, $lD, $outKb, FFI::addr($detail));
        Native::check($status, $detail);
        return $outKb[0];
    }

    /**
     * Stiffness of the clamped members in N/m (plain call). Layers: 1 to 8, as thickness and modulus arrays.
     *
     * @param list<float> $layerThickness
     * @param list<float> $layerModulus
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function clampedMemberStiffness(float $d, float $dW, array $layerThickness, array $layerModulus): float
    {
        $detail = Native::detail();
        $layerThicknessC = Native::doubles($layerThickness);
        $layerModulusC = Native::doubles($layerModulus);
        $nLayersC = Native::sameLength(['layerThickness' => $layerThickness, 'layerModulus' => $layerModulus]);
        $outKm = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_clamped_member_stiffness($d, $dW, $layerThicknessC, $layerModulusC, $nLayersC, $outKm, FFI::addr($detail));
        Native::check($status, $detail);
        return $outKm[0];
    }

    /**
     * Stiffness of the clamped members in N/m, with a settings block (cone half angle).
     *
     * @param list<float> $layerThickness
     * @param list<float> $layerModulus
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function clampedMemberStiffnessWith(Settings $settings, float $d, float $dW, array $layerThickness, array $layerModulus): float
    {
        $detail = Native::detail();
        $layerThicknessC = Native::doubles($layerThickness);
        $layerModulusC = Native::doubles($layerModulus);
        $nLayersC = Native::sameLength(['layerThickness' => $layerThickness, 'layerModulus' => $layerModulus]);
        $outKm = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_clamped_member_stiffness_with($settings->block(), $d, $dW, $layerThicknessC, $layerModulusC, $nLayersC, $outKm, FFI::addr($detail));
        Native::check($status, $detail);
        return $outKm[0];
    }

    /**
     * Factors of a preloaded bolted joint (plain call).
     *
     * @return BoltedJointResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function boltedJoint(float $kb, float $km, float $fi, float $p, float $at, float $sp, int $nBolts): BoltedJointResult
    {
        $detail = Native::detail();
        $outC = Native::ffi()->new('double[1]');
        $outSeparationFactor = Native::ffi()->new('double[1]');
        $outBoltStress = Native::ffi()->new('double[1]');
        $outProofFactor = Native::ffi()->new('double[1]');
        $outLoadFactor = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_bolted_joint($kb, $km, $fi, $p, $at, $sp, $nBolts, $outC, $outSeparationFactor, $outBoltStress, $outProofFactor, $outLoadFactor, FFI::addr($detail));
        Native::check($status, $detail);
        return new BoltedJointResult(c: $outC[0], separationFactor: $outSeparationFactor[0], boltStress: $outBoltStress[0], proofFactor: $outProofFactor[0], loadFactor: $outLoadFactor[0]);
    }

    /**
     * Tightening torque in N m (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function boltTorque(float $k, float $d, float $force): float
    {
        $detail = Native::detail();
        $outTorque = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_bolt_torque($k, $d, $force, $outTorque, FFI::addr($detail));
        Native::check($status, $detail);
        return $outTorque[0];
    }

    /**
     * Direct shear factor of a helical spring (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function helicalSpringDirectShearFactor(float $c): float
    {
        $detail = Native::detail();
        $outKs = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_helical_spring_direct_shear_factor($c, $outKs, FFI::addr($detail));
        Native::check($status, $detail);
        return $outKs[0];
    }

    /**
     * Shear stress of a helical spring (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function helicalSpringStress(float $force, float $dMean, float $d): float
    {
        $detail = Native::detail();
        $outTau = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_helical_spring_stress($force, $dMean, $d, $outTau, FFI::addr($detail));
        Native::check($status, $detail);
        return $outTau[0];
    }

    /**
     * Shear stress of a helical spring with the factor `k` (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function helicalSpringStressK(float $force, float $dMean, float $d, float $k): float
    {
        $detail = Native::detail();
        $outTau = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_helical_spring_stress_k($force, $dMean, $d, $k, $outTau, FFI::addr($detail));
        Native::check($status, $detail);
        return $outTau[0];
    }

    /**
     * Spring rate in N/m (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function helicalSpringRate(float $g, float $d, float $dMean, float $na): float
    {
        $detail = Native::detail();
        $outRate = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_helical_spring_rate($g, $d, $dMean, $na, $outRate, FFI::addr($detail));
        Native::check($status, $detail);
        return $outRate[0];
    }

    /**
     * Active coils from the total coils (`end_type`: RM_MACHDESIGN_END_*).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function helicalSpringActiveCoils(int $endType, float $nt): float
    {
        $detail = Native::detail();
        $outNa = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_helical_spring_active_coils($endType, $nt, $outNa, FFI::addr($detail));
        Native::check($status, $detail);
        return $outNa[0];
    }

    /**
     * Solid length in m (`end_type`: RM_MACHDESIGN_END_*).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function helicalSpringSolidLength(int $endType, float $d, float $nt): float
    {
        $detail = Native::detail();
        $outLength = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_helical_spring_solid_length($endType, $d, $nt, $outLength, FFI::addr($detail));
        Native::check($status, $detail);
        return $outLength[0];
    }

    /**
     * Surge frequency in Hz (`hold`: RM_MACHDESIGN_HOLD_*).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function helicalSpringSurgeFrequency(int $hold, float $g, float $d, float $dMean, float $na, float $rho): float
    {
        $detail = Native::detail();
        $outFrequency = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_helical_spring_surge_frequency($hold, $g, $d, $dMean, $na, $rho, $outFrequency, FFI::addr($detail));
        Native::check($status, $detail);
        return $outFrequency[0];
    }

    /**
     * Diameter of a solid round shaft in m, distortion energy and Goodman line (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function shaftDiameterDeGoodman(float $ma, float $mm, float $ta, float $tm, float $se, float $sut, float $kf, float $kfs, float $n): float
    {
        $detail = Native::detail();
        $outDiameter = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_shaft_diameter_de_goodman($ma, $mm, $ta, $tm, $se, $sut, $kf, $kfs, $n, $outDiameter, FFI::addr($detail));
        Native::check($status, $detail);
        return $outDiameter[0];
    }

    /**
     * Diameter of a solid round shaft in m, distortion energy and elliptic line (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function shaftDiameterDeElliptic(float $ma, float $mm, float $ta, float $tm, float $se, float $sy, float $kf, float $kfs, float $n): float
    {
        $detail = Native::detail();
        $outDiameter = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_shaft_diameter_de_elliptic($ma, $mm, $ta, $tm, $se, $sy, $kf, $kfs, $n, $outDiameter, FFI::addr($detail));
        Native::check($status, $detail);
        return $outDiameter[0];
    }

    /**
     * Safety factor of a given shaft diameter, Goodman line (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function shaftSafetyFactorDeGoodman(float $d, float $ma, float $mm, float $ta, float $tm, float $se, float $sut, float $kf, float $kfs): float
    {
        $detail = Native::detail();
        $outSafetyFactor = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_shaft_safety_factor_de_goodman($d, $ma, $mm, $ta, $tm, $se, $sut, $kf, $kfs, $outSafetyFactor, FFI::addr($detail));
        Native::check($status, $detail);
        return $outSafetyFactor[0];
    }

    /**
     * Safety factor of a given shaft diameter, elliptic line (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function shaftSafetyFactorDeElliptic(float $d, float $ma, float $mm, float $ta, float $tm, float $se, float $sy, float $kf, float $kfs): float
    {
        $detail = Native::detail();
        $outSafetyFactor = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_shaft_safety_factor_de_elliptic($d, $ma, $mm, $ta, $tm, $se, $sy, $kf, $kfs, $outSafetyFactor, FFI::addr($detail));
        Native::check($status, $detail);
        return $outSafetyFactor[0];
    }

    /**
     * Bending stress of a gear tooth in Pa (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function gearToothBendingStress(float $wt, float $b, float $m, float $y, float $k): float
    {
        $detail = Native::detail();
        $outSigma = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_gear_tooth_bending_stress($wt, $b, $m, $y, $k, $outSigma, FFI::addr($detail));
        Native::check($status, $detail);
        return $outSigma[0];
    }

    /**
     * Contact stress of a gear tooth in Pa; an internal gear has a negative `d2_m` (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function gearToothContactStress(float $wt, float $b, float $d1, float $d2, float $pressureAngle, float $ze, float $k): float
    {
        $detail = Native::detail();
        $outSigma = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_gear_tooth_contact_stress($wt, $b, $d1, $d2, $pressureAngle, $ze, $k, $outSigma, FFI::addr($detail));
        Native::check($status, $detail);
        return $outSigma[0];
    }

    /**
     * Elastic coefficient of a gear pair in sqrt(Pa) (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function elasticCoefficient(float $e1, float $nu1, float $e2, float $nu2): float
    {
        $detail = Native::detail();
        $outZe = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_elastic_coefficient($e1, $nu1, $e2, $nu2, $outZe, FFI::addr($detail));
        Native::check($status, $detail);
        return $outZe[0];
    }

    /**
     * Equivalent radial load in N; `out_is_floored` is 1 when the load is raised to `v fr_n` (plain call).
     *
     * @return BearingEquivalentRadialLoadResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function bearingEquivalentRadialLoad(float $fr, float $fa, float $x, float $y, float $v): BearingEquivalentRadialLoadResult
    {
        $detail = Native::detail();
        $outLoad = Native::ffi()->new('double[1]');
        $outIsFloored = Native::ffi()->new('int32_t[1]');
        $status = Native::ffi()->rm_machdesign_bearing_equivalent_radial_load($fr, $fa, $x, $y, $v, $outLoad, $outIsFloored, FFI::addr($detail));
        Native::check($status, $detail);
        return new BearingEquivalentRadialLoadResult(load: $outLoad[0], isFloored: $outIsFloored[0] !== 0);
    }

    /**
     * Rating life in 10^6 revolutions (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function bearingL10Life(float $c10, float $p, float $exponent): float
    {
        $detail = Native::detail();
        $outLife = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_bearing_l10_life($c10, $p, $exponent, $outLife, FFI::addr($detail));
        Native::check($status, $detail);
        return $outLife[0];
    }

    /**
     * Rating life in 10^6 revolutions, with a settings block (`kind`: RM_MACHDESIGN_BEARING_*).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function bearingL10LifeWith(Settings $settings, int $kind, float $c10, float $p): float
    {
        $detail = Native::detail();
        $outLife = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_bearing_l10_life_with($settings->block(), $kind, $c10, $p, $outLife, FFI::addr($detail));
        Native::check($status, $detail);
        return $outLife[0];
    }

    /**
     * Rating life in hours (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function bearingL10Hours(float $c10, float $p, float $exponent, float $speedRevPerS): float
    {
        $detail = Native::detail();
        $outHours = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_bearing_l10_hours($c10, $p, $exponent, $speedRevPerS, $outHours, FFI::addr($detail));
        Native::check($status, $detail);
        return $outHours[0];
    }

    /**
     * Rating life in hours, with a settings block (`kind`: RM_MACHDESIGN_BEARING_*).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function bearingL10HoursWith(Settings $settings, int $kind, float $c10, float $p, float $speedRevPerS): float
    {
        $detail = Native::detail();
        $outHours = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_bearing_l10_hours_with($settings->block(), $kind, $c10, $p, $speedRevPerS, $outHours, FFI::addr($detail));
        Native::check($status, $detail);
        return $outHours[0];
    }

    /**
     * Fatigue notch factor (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function fatigueNotchFactor(float $kt, float $q): float
    {
        $detail = Native::detail();
        $outKf = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_fatigue_notch_factor($kt, $q, $outKf, FFI::addr($detail));
        Native::check($status, $detail);
        return $outKf[0];
    }

    /**
     * Notch sensitivity of Peterson (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function notchSensitivityPeterson(float $r, float $a): float
    {
        $detail = Native::detail();
        $outQ = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_notch_sensitivity_peterson($r, $a, $outQ, FFI::addr($detail));
        Native::check($status, $detail);
        return $outQ[0];
    }

    /**
     * Notch sensitivity of Neuber (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function notchSensitivityNeuber(float $r, float $rho): float
    {
        $detail = Native::detail();
        $outQ = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_notch_sensitivity_neuber($r, $rho, $outQ, FFI::addr($detail));
        Native::check($status, $detail);
        return $outQ[0];
    }

    /**
     * Mode I stress intensity in Pa sqrt(m) (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function modeIStressIntensity(float $sigma, float $a, float $y): float
    {
        $detail = Native::detail();
        $outK = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_mode_i_stress_intensity($sigma, $a, $y, $outK, FFI::addr($detail));
        Native::check($status, $detail);
        return $outK[0];
    }

    /**
     * Critical crack length in m (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function criticalCrackLength(float $kic, float $sigma, float $y): float
    {
        $detail = Native::detail();
        $outA = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_critical_crack_length($kic, $sigma, $y, $outA, FFI::addr($detail));
        Native::check($status, $detail);
        return $outA[0];
    }

    /**
     * Paris coefficient in SI units from mm per cycle and MPa sqrt(m).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function parisCToSi(float $c, float $m): float
    {
        $detail = Native::detail();
        $outCSi = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_paris_c_to_si($c, $m, $outCSi, FFI::addr($detail));
        Native::check($status, $detail);
        return $outCSi[0];
    }

    /**
     * Cycles of crack growth from `a0_m` to `af_m` with a constant `y` (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function parisCycles(float $a0, float $af, float $deltaSigma, float $y, float $c, float $m): float
    {
        $detail = Native::detail();
        $outCycles = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_paris_cycles($a0, $af, $deltaSigma, $y, $c, $m, $outCycles, FFI::addr($detail));
        Native::check($status, $detail);
        return $outCycles[0];
    }

    /**
     * Cycles of crack growth with a geometry factor `y(a_m)` from a C function; a null `kic_pa_sqrt_m` has no limit.
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function parisCyclesWithGeometry(float $a0, float $af, float $deltaSigma, float $c, float $m, ?float $kic, int $intervals, \Closure $y): float
    {
        $detail = Native::detail();
        $kicC = Native::optional($kic);
        $outCycles = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_paris_cycles_with_geometry($a0, $af, $deltaSigma, $c, $m, $kicC, $intervals, $y, $outCycles, FFI::addr($detail));
        Native::check($status, $detail);
        return $outCycles[0];
    }

    /**
     * Safety factor of the Sines criterion (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function sinesCriterion(float $tauOctA, float $sigmaHMean, float $alpha, float $beta): float
    {
        $detail = Native::detail();
        $outN = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_sines_criterion($tauOctA, $sigmaHMean, $alpha, $beta, $outN, FFI::addr($detail));
        Native::check($status, $detail);
        return $outN[0];
    }

    /**
     * Safety factor of the Crossland criterion (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function crosslandCriterion(float $sqrtJ2A, float $sigmaHMax, float $alpha, float $beta): float
    {
        $detail = Native::detail();
        $outN = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_crossland_criterion($sqrtJ2A, $sigmaHMax, $alpha, $beta, $outN, FFI::addr($detail));
        Native::check($status, $detail);
        return $outN[0];
    }

    /**
     * Coefficient `beta` of the Sines criterion from the bending limit.
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function sinesBeta(float $f): float
    {
        $detail = Native::detail();
        $outBeta = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_sines_beta($f, $outBeta, FFI::addr($detail));
        Native::check($status, $detail);
        return $outBeta[0];
    }

    /**
     * Coefficient `alpha` of the Crossland criterion from the torsion and bending limits.
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function crosslandAlpha(float $t, float $f): float
    {
        $detail = Native::detail();
        $outAlpha = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_crossland_alpha($t, $f, $outAlpha, FFI::addr($detail));
        Native::check($status, $detail);
        return $outAlpha[0];
    }

    /**
     * Stresses at the inner and outer fibre of a curved beam in Pa (plain call).
     *
     * @return CurvedBeamStressResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function curvedBeamStress(float $moment, float $force, float $area, float $rC, float $e, float $rI, float $rO): CurvedBeamStressResult
    {
        $detail = Native::detail();
        $outInner = Native::ffi()->new('double[1]');
        $outOuter = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_curved_beam_stress($moment, $force, $area, $rC, $e, $rI, $rO, $outInner, $outOuter, FFI::addr($detail));
        Native::check($status, $detail);
        return new CurvedBeamStressResult(inner: $outInner[0], outer: $outOuter[0]);
    }

    /**
     * Neutral radius of a rectangle in m.
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function neutralRadiusRectangle(float $rI, float $h): float
    {
        $detail = Native::detail();
        $outR = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_neutral_radius_rectangle($rI, $h, $outR, FFI::addr($detail));
        Native::check($status, $detail);
        return $outR[0];
    }

    /**
     * Neutral radius of a circle in m.
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function neutralRadiusCircle(float $rC, float $radius): float
    {
        $detail = Native::detail();
        $outR = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_neutral_radius_circle($rC, $radius, $outR, FFI::addr($detail));
        Native::check($status, $detail);
        return $outR[0];
    }

    /**
     * Neutral radius of a trapezoid in m.
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function neutralRadiusTrapezoid(float $rI, float $h, float $bI, float $bO): float
    {
        $detail = Native::detail();
        $outR = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_neutral_radius_trapezoid($rI, $h, $bI, $bO, $outR, FFI::addr($detail));
        Native::check($status, $detail);
        return $outR[0];
    }

    /**
     * Neutral radius of a T section in m.
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function neutralRadiusTSection(float $rI, float $flangeWidth, float $flangeThickness, float $webThickness, float $webHeight): float
    {
        $detail = Native::detail();
        $outR = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_neutral_radius_t_section($rI, $flangeWidth, $flangeThickness, $webThickness, $webHeight, $outR, FFI::addr($detail));
        Native::check($status, $detail);
        return $outR[0];
    }

    /**
     * Eccentricity of a rectangle in m.
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function curvedBeamEccentricityRectangle(float $rI, float $h): float
    {
        $detail = Native::detail();
        $outE = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_curved_beam_eccentricity_rectangle($rI, $h, $outE, FFI::addr($detail));
        Native::check($status, $detail);
        return $outE[0];
    }

    /**
     * Eccentricity of a circle in m.
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function curvedBeamEccentricityCircle(float $rC, float $radius): float
    {
        $detail = Native::detail();
        $outE = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_curved_beam_eccentricity_circle($rC, $radius, $outE, FFI::addr($detail));
        Native::check($status, $detail);
        return $outE[0];
    }

    /**
     * Pressure of a press fit in Pa (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function interferenceFitPressure(float $delta, float $r, float $rI, float $rO, float $eI, float $nuI, float $eO, float $nuO): float
    {
        $detail = Native::detail();
        $outPressure = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_interference_fit_pressure($delta, $r, $rI, $rO, $eI, $nuI, $eO, $nuO, $outPressure, FFI::addr($detail));
        Native::check($status, $detail);
        return $outPressure[0];
    }

    /**
     * Pressure and hoop stresses of a press fit in Pa (plain call).
     *
     * @return InterferenceFitStressesResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function interferenceFitStresses(float $delta, float $r, float $rI, float $rO, float $eI, float $nuI, float $eO, float $nuO): InterferenceFitStressesResult
    {
        $detail = Native::detail();
        $outPressure = Native::ffi()->new('double[1]');
        $outHubContactHoop = Native::ffi()->new('double[1]');
        $outHubOuterHoop = Native::ffi()->new('double[1]');
        $outShaftContactHoop = Native::ffi()->new('double[1]');
        $outShaftBoreHoop = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_interference_fit_stresses($delta, $r, $rI, $rO, $eI, $nuI, $eO, $nuO, $outPressure, $outHubContactHoop, $outHubOuterHoop, $outShaftContactHoop, $outShaftBoreHoop, FFI::addr($detail));
        Native::check($status, $detail);
        return new InterferenceFitStressesResult(pressure: $outPressure[0], hubContactHoop: $outHubContactHoop[0], hubOuterHoop: $outHubOuterHoop[0], shaftContactHoop: $outShaftContactHoop[0], shaftBoreHoop: $outShaftBoreHoop[0]);
    }

    /**
     * Axial force in N and torque in N m that a press fit holds (plain call).
     *
     * @return InterferenceFitCapacityResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function interferenceFitCapacity(float $pressure, float $mu, float $r, float $length): InterferenceFitCapacityResult
    {
        $detail = Native::detail();
        $outAxialForce = Native::ffi()->new('double[1]');
        $outTorque = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_interference_fit_capacity($pressure, $mu, $r, $length, $outAxialForce, $outTorque, FFI::addr($detail));
        Native::check($status, $detail);
        return new InterferenceFitCapacityResult(axialForce: $outAxialForce[0], torque: $outTorque[0]);
    }

    /**
     * Largest stress of a group of fillet welds; `out_weld` is the index of the weld that holds the point.
     *
     * @param list<Weld> $welds
     * @return FilletWeldGroupStressResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function filletWeldGroupStress(array $welds, float $fx, float $fy, float $fz, float $mx, float $my, float $torsion): FilletWeldGroupStressResult
    {
        $detail = Native::detail();
        $weldsC = Native::welds($welds);
        $nWeldsC = Native::sameLength(['welds' => $welds]);
        $outCentroidX = Native::ffi()->new('double[1]');
        $outCentroidY = Native::ffi()->new('double[1]');
        $outArea = Native::ffi()->new('double[1]');
        $outIXx = Native::ffi()->new('double[1]');
        $outIYy = Native::ffi()->new('double[1]');
        $outIXy = Native::ffi()->new('double[1]');
        $outMaxStress = Native::ffi()->new('double[1]');
        $outPointX = Native::ffi()->new('double[1]');
        $outPointY = Native::ffi()->new('double[1]');
        $outWeld = Native::ffi()->new('int32_t[1]');
        $status = Native::ffi()->rm_machdesign_fillet_weld_group_stress($weldsC, $nWeldsC, $fx, $fy, $fz, $mx, $my, $torsion, $outCentroidX, $outCentroidY, $outArea, $outIXx, $outIYy, $outIXy, $outMaxStress, $outPointX, $outPointY, $outWeld, FFI::addr($detail));
        Native::check($status, $detail);
        return new FilletWeldGroupStressResult(centroidX: $outCentroidX[0], centroidY: $outCentroidY[0], area: $outArea[0], iXx: $outIXx[0], iYy: $outIYy[0], iXy: $outIXy[0], maxStress: $outMaxStress[0], pointX: $outPointX[0], pointY: $outPointY[0], weld: $outWeld[0]);
    }

    /**
     * Torque to raise the load in N m (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function powerScrewRaiseTorque(float $force, float $d, float $lead, float $mu, float $alpha, float $collarMu, float $collarD): float
    {
        $detail = Native::detail();
        $outTorque = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_power_screw_raise_torque($force, $d, $lead, $mu, $alpha, $collarMu, $collarD, $outTorque, FFI::addr($detail));
        Native::check($status, $detail);
        return $outTorque[0];
    }

    /**
     * Torque to lower the load in N m (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function powerScrewLowerTorque(float $force, float $d, float $lead, float $mu, float $alpha, float $collarMu, float $collarD): float
    {
        $detail = Native::detail();
        $outTorque = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_power_screw_lower_torque($force, $d, $lead, $mu, $alpha, $collarMu, $collarD, $outTorque, FFI::addr($detail));
        Native::check($status, $detail);
        return $outTorque[0];
    }

    /**
     * Efficiency of a power screw.
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function powerScrewEfficiency(float $force, float $lead, float $torque): float
    {
        $detail = Native::detail();
        $outEfficiency = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_power_screw_efficiency($force, $lead, $torque, $outEfficiency, FFI::addr($detail));
        Native::check($status, $detail);
        return $outEfficiency[0];
    }

    /**
     * `out_is_self_locking` is 1 when the screw is self locking.
     *
     * @return bool
     * @throws MachdesignException when the library refuses an argument
     */
    public static function powerScrewSelfLocking(float $d, float $lead, float $mu, float $alpha): bool
    {
        $detail = Native::detail();
        $outIsSelfLocking = Native::ffi()->new('int32_t[1]');
        $status = Native::ffi()->rm_machdesign_power_screw_self_locking($d, $lead, $mu, $alpha, $outIsSelfLocking, FFI::addr($detail));
        Native::check($status, $detail);
        return $outIsSelfLocking[0] !== 0;
    }

    /**
     * Torque of a clutch in N m, uniform wear (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function clutchTorqueUniformWear(float $faces, float $mu, float $force, float $rI, float $rO): float
    {
        $detail = Native::detail();
        $outTorque = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_clutch_torque_uniform_wear($faces, $mu, $force, $rI, $rO, $outTorque, FFI::addr($detail));
        Native::check($status, $detail);
        return $outTorque[0];
    }

    /**
     * Torque of a clutch in N m, uniform pressure (plain call).
     *
     * @return float
     * @throws MachdesignException when the library refuses an argument
     */
    public static function clutchTorqueUniformPressure(float $faces, float $mu, float $force, float $rI, float $rO): float
    {
        $detail = Native::detail();
        $outTorque = Native::ffi()->new('double[1]');
        $status = Native::ffi()->rm_machdesign_clutch_torque_uniform_pressure($faces, $mu, $force, $rI, $rO, $outTorque, FFI::addr($detail));
        Native::check($status, $detail);
        return $outTorque[0];
    }

    /**
     * `bolt_stiffness` with standard deviations (inputs independent): `inputs` has 5 measured numbers in the order ad, at, e, l_t, l_d.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function boltStiffnessU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 5);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_bolt_stiffness_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `bolt_stiffness` with correlated inputs: `values` and `std_devs` have 5 numbers in the order ad, at, e, l_t, l_d; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function boltStiffnessPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 5;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_bolt_stiffness_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `bolt_torque` with standard deviations (inputs independent): `inputs` has 3 measured numbers in the order k, d, force.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function boltTorqueU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 3);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_bolt_torque_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `bolt_torque` with correlated inputs: `values` and `std_devs` have 3 numbers in the order k, d, force; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function boltTorquePropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 3;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_bolt_torque_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `shaft_diameter_de_goodman` with standard deviations (inputs independent): `inputs` has 9 measured numbers in the order ma, mm, ta, tm, se, sut, kf, kfs, n.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function shaftDiameterDeGoodmanU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 9);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_shaft_diameter_de_goodman_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `shaft_diameter_de_goodman` with correlated inputs: `values` and `std_devs` have 9 numbers in the order ma, mm, ta, tm, se, sut, kf, kfs, n; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function shaftDiameterDeGoodmanPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 9;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_shaft_diameter_de_goodman_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `shaft_diameter_de_elliptic` with standard deviations (inputs independent): `inputs` has 9 measured numbers in the order ma, mm, ta, tm, se, sy, kf, kfs, n.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function shaftDiameterDeEllipticU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 9);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_shaft_diameter_de_elliptic_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `shaft_diameter_de_elliptic` with correlated inputs: `values` and `std_devs` have 9 numbers in the order ma, mm, ta, tm, se, sy, kf, kfs, n; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function shaftDiameterDeEllipticPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 9;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_shaft_diameter_de_elliptic_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `shaft_safety_factor_de_goodman` with standard deviations (inputs independent): `inputs` has 9 measured numbers in the order d, ma, mm, ta, tm, se, sut, kf, kfs.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function shaftSafetyFactorDeGoodmanU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 9);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_shaft_safety_factor_de_goodman_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `shaft_safety_factor_de_goodman` with correlated inputs: `values` and `std_devs` have 9 numbers in the order d, ma, mm, ta, tm, se, sut, kf, kfs; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function shaftSafetyFactorDeGoodmanPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 9;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_shaft_safety_factor_de_goodman_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `shaft_safety_factor_de_elliptic` with standard deviations (inputs independent): `inputs` has 9 measured numbers in the order d, ma, mm, ta, tm, se, sy, kf, kfs.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function shaftSafetyFactorDeEllipticU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 9);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_shaft_safety_factor_de_elliptic_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `shaft_safety_factor_de_elliptic` with correlated inputs: `values` and `std_devs` have 9 numbers in the order d, ma, mm, ta, tm, se, sy, kf, kfs; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function shaftSafetyFactorDeEllipticPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 9;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_shaft_safety_factor_de_elliptic_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `gear_tooth_bending_stress` with standard deviations (inputs independent): `inputs` has 5 measured numbers in the order wt, b, m, y, k.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function gearToothBendingStressU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 5);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_gear_tooth_bending_stress_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `gear_tooth_bending_stress` with correlated inputs: `values` and `std_devs` have 5 numbers in the order wt, b, m, y, k; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function gearToothBendingStressPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 5;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_gear_tooth_bending_stress_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `gear_tooth_contact_stress` with standard deviations (inputs independent): `inputs` has 7 measured numbers in the order wt, b, d1, d2, pressure_angle, ze, k.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function gearToothContactStressU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 7);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_gear_tooth_contact_stress_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `gear_tooth_contact_stress` with correlated inputs: `values` and `std_devs` have 7 numbers in the order wt, b, d1, d2, pressure_angle, ze, k; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function gearToothContactStressPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 7;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_gear_tooth_contact_stress_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `elastic_coefficient` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order e1, nu1, e2, nu2.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function elasticCoefficientU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 4);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_elastic_coefficient_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `elastic_coefficient` with correlated inputs: `values` and `std_devs` have 4 numbers in the order e1, nu1, e2, nu2; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function elasticCoefficientPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 4;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_elastic_coefficient_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `bearing_l10_life` with standard deviations (inputs independent): `inputs` has 3 measured numbers in the order c10, p, exponent.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function bearingL10LifeU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 3);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_bearing_l10_life_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `bearing_l10_life` with correlated inputs: `values` and `std_devs` have 3 numbers in the order c10, p, exponent; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function bearingL10LifePropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 3;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_bearing_l10_life_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `bearing_l10_hours` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order c10, p, exponent, speed.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function bearingL10HoursU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 4);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_bearing_l10_hours_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `bearing_l10_hours` with correlated inputs: `values` and `std_devs` have 4 numbers in the order c10, p, exponent, speed; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function bearingL10HoursPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 4;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_bearing_l10_hours_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `bearing_equivalent_radial_load` with standard deviations (inputs independent): `inputs` has 5 measured numbers in the order fr, fa, x, y, v.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function bearingEquivalentRadialLoadU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 5);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_bearing_equivalent_radial_load_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `bearing_equivalent_radial_load` with correlated inputs: `values` and `std_devs` have 5 numbers in the order fr, fa, x, y, v; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function bearingEquivalentRadialLoadPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 5;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_bearing_equivalent_radial_load_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `modified_goodman` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order sa, sm, se, sut.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function modifiedGoodmanU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 4);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_modified_goodman_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `modified_goodman` with correlated inputs: `values` and `std_devs` have 4 numbers in the order sa, sm, se, sut; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function modifiedGoodmanPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 4;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_modified_goodman_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `soderberg` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order sa, sm, se, sy.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function soderbergU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 4);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_soderberg_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `soderberg` with correlated inputs: `values` and `std_devs` have 4 numbers in the order sa, sm, se, sy; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function soderbergPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 4;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_soderberg_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `gerber` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order sa, sm, se, sut.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function gerberU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 4);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_gerber_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `gerber` with correlated inputs: `values` and `std_devs` have 4 numbers in the order sa, sm, se, sut; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function gerberPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 4;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_gerber_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `elliptic` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order sa, sm, se, sy.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function ellipticU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 4);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_elliptic_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `elliptic` with correlated inputs: `values` and `std_devs` have 4 numbers in the order sa, sm, se, sy; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function ellipticPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 4;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_elliptic_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `langer_first_cycle` with standard deviations (inputs independent): `inputs` has 3 measured numbers in the order sa, sm, sy.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function langerFirstCycleU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 3);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_langer_first_cycle_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `langer_first_cycle` with correlated inputs: `values` and `std_devs` have 3 numbers in the order sa, sm, sy; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function langerFirstCyclePropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 3;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_langer_first_cycle_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `surface_factor` with standard deviations (inputs independent): `inputs` has 3 measured numbers in the order sut, a, b.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function surfaceFactorU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 3);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_surface_factor_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `surface_factor` with correlated inputs: `values` and `std_devs` have 3 numbers in the order sut, a, b; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function surfaceFactorPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 3;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_surface_factor_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `basquin_strength` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order cycles, sut, se, f.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function basquinStrengthU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 4);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_basquin_strength_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `basquin_strength` with correlated inputs: `values` and `std_devs` have 4 numbers in the order cycles, sut, se, f; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function basquinStrengthPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 4;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_basquin_strength_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `basquin_cycles` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order sa_reversed, sut, se, f.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function basquinCyclesU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 4);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_basquin_cycles_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `basquin_cycles` with correlated inputs: `values` and `std_devs` have 4 numbers in the order sa_reversed, sut, se, f; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function basquinCyclesPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 4;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_basquin_cycles_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `fatigue_notch_factor` with standard deviations (inputs independent): `inputs` has 2 measured numbers in the order kt, q.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function fatigueNotchFactorU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 2);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_fatigue_notch_factor_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `fatigue_notch_factor` with correlated inputs: `values` and `std_devs` have 2 numbers in the order kt, q; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function fatigueNotchFactorPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 2;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_fatigue_notch_factor_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `notch_sensitivity_peterson` with standard deviations (inputs independent): `inputs` has 2 measured numbers in the order r, a.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function notchSensitivityPetersonU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 2);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_notch_sensitivity_peterson_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `notch_sensitivity_peterson` with correlated inputs: `values` and `std_devs` have 2 numbers in the order r, a; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function notchSensitivityPetersonPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 2;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_notch_sensitivity_peterson_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `notch_sensitivity_neuber` with standard deviations (inputs independent): `inputs` has 2 measured numbers in the order r, rho.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function notchSensitivityNeuberU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 2);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_notch_sensitivity_neuber_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `notch_sensitivity_neuber` with correlated inputs: `values` and `std_devs` have 2 numbers in the order r, rho; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function notchSensitivityNeuberPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 2;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_notch_sensitivity_neuber_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `mode_i_stress_intensity` with standard deviations (inputs independent): `inputs` has 3 measured numbers in the order sigma, a, y.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function modeIStressIntensityU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 3);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_mode_i_stress_intensity_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `mode_i_stress_intensity` with correlated inputs: `values` and `std_devs` have 3 numbers in the order sigma, a, y; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function modeIStressIntensityPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 3;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_mode_i_stress_intensity_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `critical_crack_length` with standard deviations (inputs independent): `inputs` has 3 measured numbers in the order kic, sigma, y.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function criticalCrackLengthU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 3);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_critical_crack_length_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `critical_crack_length` with correlated inputs: `values` and `std_devs` have 3 numbers in the order kic, sigma, y; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function criticalCrackLengthPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 3;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_critical_crack_length_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `paris_c_to_si` with standard deviations (inputs independent): `inputs` has 2 measured numbers in the order c, m.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function parisCToSiU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 2);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_paris_c_to_si_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `paris_c_to_si` with correlated inputs: `values` and `std_devs` have 2 numbers in the order c, m; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function parisCToSiPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 2;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_paris_c_to_si_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `paris_cycles` with standard deviations (inputs independent): `inputs` has 6 measured numbers in the order a0, af, delta_sigma, y, c, m.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function parisCyclesU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 6);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_paris_cycles_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `paris_cycles` with correlated inputs: `values` and `std_devs` have 6 numbers in the order a0, af, delta_sigma, y, c, m; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function parisCyclesPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 6;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_paris_cycles_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `sines_criterion` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order tau_oct_a, sigma_h_mean, alpha, beta.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function sinesCriterionU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 4);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_sines_criterion_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `sines_criterion` with correlated inputs: `values` and `std_devs` have 4 numbers in the order tau_oct_a, sigma_h_mean, alpha, beta; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function sinesCriterionPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 4;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_sines_criterion_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `crossland_criterion` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order sqrt_j2_a, sigma_h_max, alpha, beta.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function crosslandCriterionU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 4);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_crossland_criterion_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `crossland_criterion` with correlated inputs: `values` and `std_devs` have 4 numbers in the order sqrt_j2_a, sigma_h_max, alpha, beta; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function crosslandCriterionPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 4;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_crossland_criterion_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `sines_beta` with standard deviations (inputs independent): `inputs` has 1 measured numbers in the order f.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function sinesBetaU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 1);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_sines_beta_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `sines_beta` with correlated inputs: `values` and `std_devs` have 1 numbers in the order f; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function sinesBetaPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 1;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_sines_beta_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `crossland_alpha` with standard deviations (inputs independent): `inputs` has 2 measured numbers in the order t, f.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function crosslandAlphaU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 2);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_crossland_alpha_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `crossland_alpha` with correlated inputs: `values` and `std_devs` have 2 numbers in the order t, f; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function crosslandAlphaPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 2;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_crossland_alpha_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `neutral_radius_rectangle` with standard deviations (inputs independent): `inputs` has 2 measured numbers in the order r_i, h.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function neutralRadiusRectangleU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 2);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_neutral_radius_rectangle_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `neutral_radius_rectangle` with correlated inputs: `values` and `std_devs` have 2 numbers in the order r_i, h; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function neutralRadiusRectanglePropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 2;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_neutral_radius_rectangle_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `neutral_radius_circle` with standard deviations (inputs independent): `inputs` has 2 measured numbers in the order r_c, radius.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function neutralRadiusCircleU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 2);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_neutral_radius_circle_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `neutral_radius_circle` with correlated inputs: `values` and `std_devs` have 2 numbers in the order r_c, radius; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function neutralRadiusCirclePropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 2;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_neutral_radius_circle_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `neutral_radius_trapezoid` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order r_i, h, b_i, b_o.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function neutralRadiusTrapezoidU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 4);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_neutral_radius_trapezoid_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `neutral_radius_trapezoid` with correlated inputs: `values` and `std_devs` have 4 numbers in the order r_i, h, b_i, b_o; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function neutralRadiusTrapezoidPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 4;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_neutral_radius_trapezoid_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `neutral_radius_t_section` with standard deviations (inputs independent): `inputs` has 5 measured numbers in the order r_i, flange_width, flange_thickness, web_thickness, web_height.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function neutralRadiusTSectionU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 5);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_neutral_radius_t_section_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `neutral_radius_t_section` with correlated inputs: `values` and `std_devs` have 5 numbers in the order r_i, flange_width, flange_thickness, web_thickness, web_height; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function neutralRadiusTSectionPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 5;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_neutral_radius_t_section_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `curved_beam_eccentricity_rectangle` with standard deviations (inputs independent): `inputs` has 2 measured numbers in the order r_i, h.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function curvedBeamEccentricityRectangleU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 2);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_curved_beam_eccentricity_rectangle_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `curved_beam_eccentricity_rectangle` with correlated inputs: `values` and `std_devs` have 2 numbers in the order r_i, h; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function curvedBeamEccentricityRectanglePropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 2;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_curved_beam_eccentricity_rectangle_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `curved_beam_eccentricity_circle` with standard deviations (inputs independent): `inputs` has 2 measured numbers in the order r_c, radius.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function curvedBeamEccentricityCircleU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 2);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_curved_beam_eccentricity_circle_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `curved_beam_eccentricity_circle` with correlated inputs: `values` and `std_devs` have 2 numbers in the order r_c, radius; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function curvedBeamEccentricityCirclePropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 2;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_curved_beam_eccentricity_circle_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `interference_fit_pressure` with standard deviations (inputs independent): `inputs` has 8 measured numbers in the order delta, r, r_i, r_o, e_i, nu_i, e_o, nu_o.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function interferenceFitPressureU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 8);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_interference_fit_pressure_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `interference_fit_pressure` with correlated inputs: `values` and `std_devs` have 8 numbers in the order delta, r, r_i, r_o, e_i, nu_i, e_o, nu_o; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function interferenceFitPressurePropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 8;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_interference_fit_pressure_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `power_screw_raise_torque` with standard deviations (inputs independent): `inputs` has 7 measured numbers in the order force, d, lead, mu, alpha, collar_mu, collar_d.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function powerScrewRaiseTorqueU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 7);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_power_screw_raise_torque_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `power_screw_raise_torque` with correlated inputs: `values` and `std_devs` have 7 numbers in the order force, d, lead, mu, alpha, collar_mu, collar_d; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function powerScrewRaiseTorquePropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 7;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_power_screw_raise_torque_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `power_screw_lower_torque` with standard deviations (inputs independent): `inputs` has 7 measured numbers in the order force, d, lead, mu, alpha, collar_mu, collar_d.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function powerScrewLowerTorqueU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 7);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_power_screw_lower_torque_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `power_screw_lower_torque` with correlated inputs: `values` and `std_devs` have 7 numbers in the order force, d, lead, mu, alpha, collar_mu, collar_d; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function powerScrewLowerTorquePropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 7;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_power_screw_lower_torque_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `power_screw_efficiency` with standard deviations (inputs independent): `inputs` has 3 measured numbers in the order force, lead, torque.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function powerScrewEfficiencyU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 3);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_power_screw_efficiency_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `power_screw_efficiency` with correlated inputs: `values` and `std_devs` have 3 numbers in the order force, lead, torque; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function powerScrewEfficiencyPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 3;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_power_screw_efficiency_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `clutch_torque_uniform_wear` with standard deviations (inputs independent): `inputs` has 5 measured numbers in the order faces, mu, force, r_i, r_o.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function clutchTorqueUniformWearU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 5);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_clutch_torque_uniform_wear_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `clutch_torque_uniform_wear` with correlated inputs: `values` and `std_devs` have 5 numbers in the order faces, mu, force, r_i, r_o; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function clutchTorqueUniformWearPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 5;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_clutch_torque_uniform_wear_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `clutch_torque_uniform_pressure` with standard deviations (inputs independent): `inputs` has 5 measured numbers in the order faces, mu, force, r_i, r_o.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function clutchTorqueUniformPressureU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 5);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_clutch_torque_uniform_pressure_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `clutch_torque_uniform_pressure` with correlated inputs: `values` and `std_devs` have 5 numbers in the order faces, mu, force, r_i, r_o; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function clutchTorqueUniformPressurePropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 5;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_clutch_torque_uniform_pressure_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `helical_spring_direct_shear_factor` with standard deviations (inputs independent): `inputs` has 1 measured numbers in the order c.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function helicalSpringDirectShearFactorU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 1);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_helical_spring_direct_shear_factor_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `helical_spring_direct_shear_factor` with correlated inputs: `values` and `std_devs` have 1 numbers in the order c; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function helicalSpringDirectShearFactorPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 1;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_helical_spring_direct_shear_factor_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `helical_spring_stress` with standard deviations (inputs independent): `inputs` has 3 measured numbers in the order force, d_mean, d.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function helicalSpringStressU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 3);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_helical_spring_stress_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `helical_spring_stress` with correlated inputs: `values` and `std_devs` have 3 numbers in the order force, d_mean, d; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function helicalSpringStressPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 3;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_helical_spring_stress_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `helical_spring_stress_k` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order force, d_mean, d, k.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function helicalSpringStressKU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 4);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_helical_spring_stress_k_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `helical_spring_stress_k` with correlated inputs: `values` and `std_devs` have 4 numbers in the order force, d_mean, d, k; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function helicalSpringStressKPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 4;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_helical_spring_stress_k_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `helical_spring_rate` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order g, d, d_mean, na.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function helicalSpringRateU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 4);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_helical_spring_rate_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `helical_spring_rate` with correlated inputs: `values` and `std_devs` have 4 numbers in the order g, d, d_mean, na; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function helicalSpringRatePropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 4;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_helical_spring_rate_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `octahedral_shear_stress` with standard deviations (inputs independent): `inputs` has 3 measured numbers in the order s1, s2, s3.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function octahedralShearStressU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 3);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_octahedral_shear_stress_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `octahedral_shear_stress` with correlated inputs: `values` and `std_devs` have 3 numbers in the order s1, s2, s3; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function octahedralShearStressPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 3;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_octahedral_shear_stress_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `von_mises_stress` with standard deviations (inputs independent): `inputs` has 6 measured numbers in the order sigma_xx, sigma_yy, sigma_zz, sigma_xy, sigma_yz, sigma_zx.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function vonMisesStressU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 6);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_von_mises_stress_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `von_mises_stress` with correlated inputs: `values` and `std_devs` have 6 numbers in the order sigma_xx, sigma_yy, sigma_zz, sigma_xy, sigma_yz, sigma_zx; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function vonMisesStressPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 6;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_von_mises_stress_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `tresca_stress` with standard deviations (inputs independent): `inputs` has 3 measured numbers in the order s1, s2, s3.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function trescaStressU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 3);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_tresca_stress_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `tresca_stress` with correlated inputs: `values` and `std_devs` have 3 numbers in the order s1, s2, s3; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function trescaStressPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 3;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_tresca_stress_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `von_mises_safety_factor` with standard deviations (inputs independent): `inputs` has 7 measured numbers in the order sigma_xx, sigma_yy, sigma_zz, sigma_xy, sigma_yz, sigma_zx, sy.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function vonMisesSafetyFactorU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 7);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_von_mises_safety_factor_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `von_mises_safety_factor` with correlated inputs: `values` and `std_devs` have 7 numbers in the order sigma_xx, sigma_yy, sigma_zz, sigma_xy, sigma_yz, sigma_zx, sy; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function vonMisesSafetyFactorPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 7;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_von_mises_safety_factor_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `tresca_safety_factor` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order s1, s2, s3, sy.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function trescaSafetyFactorU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 4);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_tresca_safety_factor_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `tresca_safety_factor` with correlated inputs: `values` and `std_devs` have 4 numbers in the order s1, s2, s3, sy; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function trescaSafetyFactorPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 4;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_tresca_safety_factor_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `max_normal_stress_safety_factor` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order s1, s3, sut, suc.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function maxNormalStressSafetyFactorU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 4);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_max_normal_stress_safety_factor_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `max_normal_stress_safety_factor` with correlated inputs: `values` and `std_devs` have 4 numbers in the order s1, s3, sut, suc; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function maxNormalStressSafetyFactorPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 4;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_max_normal_stress_safety_factor_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `coulomb_mohr_safety_factor` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order s1, s3, sut, suc.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function coulombMohrSafetyFactorU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 4);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_coulomb_mohr_safety_factor_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `coulomb_mohr_safety_factor` with correlated inputs: `values` and `std_devs` have 4 numbers in the order s1, s3, sut, suc; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function coulombMohrSafetyFactorPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 4;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_coulomb_mohr_safety_factor_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * `modified_mohr_safety_factor` with standard deviations (inputs independent): `inputs` has 4 measured numbers in the order s1, s3, sut, suc.
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @return Uncertain
     * @throws MachdesignException when the library refuses an argument
     */
    public static function modifiedMohrSafetyFactorU(array $inputs): Uncertain
    {
        $detail = Native::detail();
        $inputsC = Native::measured($inputs, 4);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $status = Native::ffi()->rm_machdesign_modified_mohr_safety_factor_u($inputsC, FFI::addr($result), FFI::addr($detail));
        Native::check($status, $detail);
        return Native::uncertain($result);
    }

    /**
     * `modified_mohr_safety_factor` with correlated inputs: `values` and `std_devs` have 4 numbers in the order s1, s3, sut, suc; `correlation` is
     *
     * @param list<Measured> $inputs the arguments in the order of the plain call
     * @param list<list<float>>|null $correlation a square matrix, or null for no correlation
     * @return Propagated
     * @throws MachdesignException when the library refuses an argument
     */
    public static function modifiedMohrSafetyFactorPropagate(array $inputs, ?array $correlation = null): Propagated
    {
        $detail = Native::detail();
        $n = 4;
        $values = Native::doubles(array_map(static fn (Measured $m): float => $m->value, $inputs));
        $sds = Native::doubles(array_map(static fn (Measured $m): float => $m->stdDev, $inputs));
        $corr = Native::correlation($correlation, $n);
        $result = Native::ffi()->new('rm_machdesign_uncertain');
        $gradient = Native::ffi()->new('double[' . $n . ']');
        $status = Native::ffi()->rm_machdesign_modified_mohr_safety_factor_propagate($values, $sds, $corr, FFI::addr($result), $gradient, FFI::addr($detail));
        Native::check($status, $detail);
        return new Propagated(Native::uncertain($result), Native::list($gradient, $n));
    }

    /**
     * Octahedral shear stress for each element.
     *
     * @param list<float> $s1
     * @param list<float> $s2
     * @param list<float> $s3
     * @return BatchResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function octahedralShearStressBatch(array $s1, array $s2, array $s3): BatchResult
    {
        $detail = Native::detail();
        $s1C = Native::doubles($s1);
        $s2C = Native::doubles($s2);
        $s3C = Native::doubles($s3);
        $lenC = Native::sameLength(['s1' => $s1, 's2' => $s2, 's3' => $s3]);
        $out = Native::ffi()->new('double[' . max($lenC, 1) . ']');
        $badIndex = Native::ffi()->new('size_t[1]');
        $badStatus = Native::ffi()->new('int32_t[1]');
        $status = Native::ffi()->rm_machdesign_octahedral_shear_stress_batch($s1C, $s2C, $s3C, $lenC, $out, $lenC, $badIndex, $badStatus, FFI::addr($detail));
        Native::check($status, $detail);
        return Native::batch($out, $lenC, $badIndex[0], $badStatus[0]);
    }

    /**
     * Tresca stress for each element.
     *
     * @param list<float> $s1
     * @param list<float> $s2
     * @param list<float> $s3
     * @return BatchResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function trescaStressBatch(array $s1, array $s2, array $s3): BatchResult
    {
        $detail = Native::detail();
        $s1C = Native::doubles($s1);
        $s2C = Native::doubles($s2);
        $s3C = Native::doubles($s3);
        $lenC = Native::sameLength(['s1' => $s1, 's2' => $s2, 's3' => $s3]);
        $out = Native::ffi()->new('double[' . max($lenC, 1) . ']');
        $badIndex = Native::ffi()->new('size_t[1]');
        $badStatus = Native::ffi()->new('int32_t[1]');
        $status = Native::ffi()->rm_machdesign_tresca_stress_batch($s1C, $s2C, $s3C, $lenC, $out, $lenC, $badIndex, $badStatus, FFI::addr($detail));
        Native::check($status, $detail);
        return Native::batch($out, $lenC, $badIndex[0], $badStatus[0]);
    }

    /**
     * Helical spring shear stress for each element.
     *
     * @param list<float> $force
     * @param list<float> $dMean
     * @param list<float> $d
     * @return BatchResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function helicalSpringStressBatch(array $force, array $dMean, array $d): BatchResult
    {
        $detail = Native::detail();
        $forceC = Native::doubles($force);
        $dMeanC = Native::doubles($dMean);
        $dC = Native::doubles($d);
        $lenC = Native::sameLength(['force' => $force, 'dMean' => $dMean, 'd' => $d]);
        $out = Native::ffi()->new('double[' . max($lenC, 1) . ']');
        $badIndex = Native::ffi()->new('size_t[1]');
        $badStatus = Native::ffi()->new('int32_t[1]');
        $status = Native::ffi()->rm_machdesign_helical_spring_stress_batch($forceC, $dMeanC, $dC, $lenC, $out, $lenC, $badIndex, $badStatus, FFI::addr($detail));
        Native::check($status, $detail);
        return Native::batch($out, $lenC, $badIndex[0], $badStatus[0]);
    }

    /**
     * Helical spring rate for each element.
     *
     * @param list<float> $g
     * @param list<float> $d
     * @param list<float> $dMean
     * @param list<float> $na
     * @return BatchResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function helicalSpringRateBatch(array $g, array $d, array $dMean, array $na): BatchResult
    {
        $detail = Native::detail();
        $gC = Native::doubles($g);
        $dC = Native::doubles($d);
        $dMeanC = Native::doubles($dMean);
        $naC = Native::doubles($na);
        $lenC = Native::sameLength(['g' => $g, 'd' => $d, 'dMean' => $dMean, 'na' => $na]);
        $out = Native::ffi()->new('double[' . max($lenC, 1) . ']');
        $badIndex = Native::ffi()->new('size_t[1]');
        $badStatus = Native::ffi()->new('int32_t[1]');
        $status = Native::ffi()->rm_machdesign_helical_spring_rate_batch($gC, $dC, $dMeanC, $naC, $lenC, $out, $lenC, $badIndex, $badStatus, FFI::addr($detail));
        Native::check($status, $detail);
        return Native::batch($out, $lenC, $badIndex[0], $badStatus[0]);
    }

    /**
     * Bolt tightening torque for each element.
     *
     * @param list<float> $k
     * @param list<float> $d
     * @param list<float> $force
     * @return BatchResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function boltTorqueBatch(array $k, array $d, array $force): BatchResult
    {
        $detail = Native::detail();
        $kC = Native::doubles($k);
        $dC = Native::doubles($d);
        $forceC = Native::doubles($force);
        $lenC = Native::sameLength(['k' => $k, 'd' => $d, 'force' => $force]);
        $out = Native::ffi()->new('double[' . max($lenC, 1) . ']');
        $badIndex = Native::ffi()->new('size_t[1]');
        $badStatus = Native::ffi()->new('int32_t[1]');
        $status = Native::ffi()->rm_machdesign_bolt_torque_batch($kC, $dC, $forceC, $lenC, $out, $lenC, $badIndex, $badStatus, FFI::addr($detail));
        Native::check($status, $detail);
        return Native::batch($out, $lenC, $badIndex[0], $badStatus[0]);
    }

    /**
     * Gear tooth bending stress for each element.
     *
     * @param list<float> $wt
     * @param list<float> $b
     * @param list<float> $m
     * @param list<float> $y
     * @param list<float> $k
     * @return BatchResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function gearToothBendingStressBatch(array $wt, array $b, array $m, array $y, array $k): BatchResult
    {
        $detail = Native::detail();
        $wtC = Native::doubles($wt);
        $bC = Native::doubles($b);
        $mC = Native::doubles($m);
        $yC = Native::doubles($y);
        $kC = Native::doubles($k);
        $lenC = Native::sameLength(['wt' => $wt, 'b' => $b, 'm' => $m, 'y' => $y, 'k' => $k]);
        $out = Native::ffi()->new('double[' . max($lenC, 1) . ']');
        $badIndex = Native::ffi()->new('size_t[1]');
        $badStatus = Native::ffi()->new('int32_t[1]');
        $status = Native::ffi()->rm_machdesign_gear_tooth_bending_stress_batch($wtC, $bC, $mC, $yC, $kC, $lenC, $out, $lenC, $badIndex, $badStatus, FFI::addr($detail));
        Native::check($status, $detail);
        return Native::batch($out, $lenC, $badIndex[0], $badStatus[0]);
    }

    /**
     * Endurance limit estimate of a test bar for each element, with a settings block.
     *
     * @param list<float> $sut
     * @return BatchResult
     * @throws MachdesignException when the library refuses an argument
     */
    public static function enduranceLimitEstimateBatch(Settings $settings, array $sut): BatchResult
    {
        $detail = Native::detail();
        $sutC = Native::doubles($sut);
        $lenC = Native::sameLength(['sut' => $sut]);
        $out = Native::ffi()->new('double[' . max($lenC, 1) . ']');
        $badIndex = Native::ffi()->new('size_t[1]');
        $badStatus = Native::ffi()->new('int32_t[1]');
        $status = Native::ffi()->rm_machdesign_endurance_limit_estimate_batch($settings->block(), $sutC, $lenC, $out, $lenC, $badIndex, $badStatus, FFI::addr($detail));
        Native::check($status, $detail);
        return Native::batch($out, $lenC, $badIndex[0], $badStatus[0]);
    }
}
