# Worked examples

Each example is a task from daily design work. The Rust and Python programs print the same result.

## Tightening torque of an M12 bolt

A bolt of 12 mm nominal diameter must carry a clamp force of 8 kN. The nut factor is 0.2, and the torque is in N m.

```rust
use ricemath_machdesign::bolt::bolt_torque;

fn main() -> Result<(), String> {
    let torque = bolt_torque(0.2, 0.012, 8000.0).map_err(|e| format!("{e:?}"))?;
    println!("{:.1} N m", torque);
    Ok(())
}
```

```python
from pyrmathmachdesign import bolt_torque

print(f"{bolt_torque(0.2, 0.012, 8000.0):.1f} N m")
```

```text
19.2 N m
```

Tighten the nut to 19.2 N m to reach the clamp force of 8 kN.

## Shear stress of a helical spring

A spring carries 100 N. The mean coil diameter is 20 mm and the wire diameter is 2 mm. The stress is in MPa.

```rust
use ricemath_machdesign::spring::helical_spring_stress;

fn main() -> Result<(), String> {
    let stress = helical_spring_stress(100.0, 0.02, 0.002).map_err(|e| format!("{e:?}"))?;
    println!("{:.1} MPa", stress / 1e6);
    Ok(())
}
```

```python
from pyrmathmachdesign import helical_spring_stress

print(f"{helical_spring_stress(100.0, 0.02, 0.002) / 1e6:.1f} MPa")
```

```text
668.5 MPa
```

The wire carries 668.5 MPa of shear stress at this load, so compare it with the allowable shear stress of the wire material.

## Endurance limit of a steel with 700 MPa ultimate strength

A steel part has an ultimate tensile strength of 700 MPa. The estimate of its endurance limit is in MPa.

```rust
use ricemath_machdesign::fatigue::endurance_limit_estimate;

fn main() -> Result<(), String> {
    let se = endurance_limit_estimate(700e6).map_err(|e| format!("{e:?}"))?;
    println!("{:.1} MPa", se / 1e6);
    Ok(())
}
```

```python
from pyrmathmachdesign import endurance_limit_estimate

print(f"{endurance_limit_estimate(700e6) / 1e6:.1f} MPa")
```

```text
350.0 MPa
```

A part of this steel can resist about 350 MPa of stress reversals for a long life, but use this value only as a first estimate.
