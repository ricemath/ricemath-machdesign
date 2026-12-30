<?php
// DO NOT EDIT: written by tools/gen_php.py from capi/include/ricemath_machdesign.h.

declare(strict_types=1);

namespace RiceMath\Machdesign;

/** A number with its standard deviation (an input of `U` and `Propagate`). */
final readonly class Measured
{
    public function __construct(public float $value, public float $stdDev = 0.0)
    {
    }
}

/** The kind of a warning. */
enum WarningKind: int
{
    case NearLimit = 1;
    case OutsideCalibration = 2;
}

/** A warning of a result: its kind and the name of the input. */
final readonly class Warning
{
    public function __construct(public WarningKind $kind, public string $input)
    {
    }
}

/** A result with a standard deviation and a note (null when there is none). */
final readonly class Uncertain
{
    public function __construct(public float $value, public float $stdDev, public ?Warning $warning)
    {
    }
}

/** An uncertain result and its gradient (the derivative for each argument). */
final readonly class Propagated
{
    /** @param list<float> $gradient */
    public function __construct(public Uncertain $result, public array $gradient)
    {
    }
}

/** The result of a batch call: one value for each element. */
final readonly class BatchResult
{
    /**
     * @param list<float> $values NaN for an element that the library refused
     * @param int|null $firstBadIndex the index of the first refused element, or null
     * @param ErrorKind|null $firstBadKind the kind of its error, or null
     */
    public function __construct(
        public array $values,
        public ?int $firstBadIndex,
        public ?ErrorKind $firstBadKind,
    ) {
    }
}

/** One fillet weld: end points in m and the leg in m. */
final readonly class Weld
{
    public function __construct(
        public float $x1,
        public float $y1,
        public float $x2,
        public float $y2,
        public float $leg,
    ) {
    }
}

/** The results of `stress_transform_2d`. */
final readonly class StressTransform2dResult
{
    public function __construct(
        public float $sigmaX,
        public float $sigmaY,
        public float $tau,
    ) {
    }
}

/** The results of `mohr_circle_2d`. */
final readonly class MohrCircle2dResult
{
    public function __construct(
        public float $centre,
        public float $radius,
        public float $sigma1,
        public float $sigma2,
        public float $tauMax,
        public float $thetaP,
    ) {
    }
}

/** The results of `stress_invariants_3d`. */
final readonly class StressInvariants3dResult
{
    public function __construct(
        public float $i1,
        public float $i2,
        public float $i3,
    ) {
    }
}

/** The results of `principal_stresses_3d`. */
final readonly class PrincipalStresses3dResult
{
    public function __construct(
        public float $sigma1,
        public float $sigma2,
        public float $sigma3,
    ) {
    }
}

/** The results of `von_mises_safety_factor`. */
final readonly class VonMisesSafetyFactorResult
{
    public function __construct(
        public float $safetyFactor,
        public bool $noLoad,
    ) {
    }
}

/** The results of `tresca_safety_factor`. */
final readonly class TrescaSafetyFactorResult
{
    public function __construct(
        public float $safetyFactor,
        public bool $noLoad,
    ) {
    }
}

/** The results of `max_normal_stress_safety_factor`. */
final readonly class MaxNormalStressSafetyFactorResult
{
    public function __construct(
        public float $safetyFactor,
        public bool $noLoad,
    ) {
    }
}

/** The results of `coulomb_mohr_safety_factor`. */
final readonly class CoulombMohrSafetyFactorResult
{
    public function __construct(
        public float $safetyFactor,
        public bool $noLoad,
    ) {
    }
}

/** The results of `modified_mohr_safety_factor`. */
final readonly class ModifiedMohrSafetyFactorResult
{
    public function __construct(
        public float $safetyFactor,
        public bool $noLoad,
    ) {
    }
}

/** The results of `marin_endurance_limit`. */
final readonly class MarinEnduranceLimitResult
{
    public function __construct(
        public float $se,
        public array $used,
    ) {
    }
}

/** The results of `basquin_cycles`. */
final readonly class BasquinCyclesResult
{
    public function __construct(
        public float $cycles,
        public bool $noFailure,
    ) {
    }
}

/** The results of `modified_goodman`. */
final readonly class ModifiedGoodmanResult
{
    public function __construct(
        public float $safetyFactor,
        public bool $noLoad,
    ) {
    }
}

/** The results of `soderberg`. */
final readonly class SoderbergResult
{
    public function __construct(
        public float $safetyFactor,
        public bool $noLoad,
    ) {
    }
}

/** The results of `gerber`. */
final readonly class GerberResult
{
    public function __construct(
        public float $safetyFactor,
        public bool $noLoad,
    ) {
    }
}

/** The results of `elliptic`. */
final readonly class EllipticResult
{
    public function __construct(
        public float $safetyFactor,
        public bool $noLoad,
    ) {
    }
}

/** The results of `langer_first_cycle`. */
final readonly class LangerFirstCycleResult
{
    public function __construct(
        public float $safetyFactor,
        public bool $noLoad,
    ) {
    }
}

/** The results of `hertz_sphere_contact`. */
final readonly class HertzSphereContactResult
{
    public function __construct(
        public float $a,
        public float $pMax,
        public float $approach,
    ) {
    }
}

/** The results of `hertz_cylinder_contact`. */
final readonly class HertzCylinderContactResult
{
    public function __construct(
        public float $b,
        public float $pMax,
    ) {
    }
}

/** The results of `bolted_joint`. */
final readonly class BoltedJointResult
{
    public function __construct(
        public float $c,
        public float $separationFactor,
        public float $boltStress,
        public float $proofFactor,
        public float $loadFactor,
    ) {
    }
}

/** The results of `bearing_equivalent_radial_load`. */
final readonly class BearingEquivalentRadialLoadResult
{
    public function __construct(
        public float $load,
        public bool $isFloored,
    ) {
    }
}

/** The results of `curved_beam_stress`. */
final readonly class CurvedBeamStressResult
{
    public function __construct(
        public float $inner,
        public float $outer,
    ) {
    }
}

/** The results of `interference_fit_stresses`. */
final readonly class InterferenceFitStressesResult
{
    public function __construct(
        public float $pressure,
        public float $hubContactHoop,
        public float $hubOuterHoop,
        public float $shaftContactHoop,
        public float $shaftBoreHoop,
    ) {
    }
}

/** The results of `interference_fit_capacity`. */
final readonly class InterferenceFitCapacityResult
{
    public function __construct(
        public float $axialForce,
        public float $torque,
    ) {
    }
}

/** The results of `fillet_weld_group_stress`. */
final readonly class FilletWeldGroupStressResult
{
    public function __construct(
        public float $centroidX,
        public float $centroidY,
        public float $area,
        public float $iXx,
        public float $iYy,
        public float $iXy,
        public float $maxStress,
        public float $pointX,
        public float $pointY,
        public int $weld,
    ) {
    }
}
