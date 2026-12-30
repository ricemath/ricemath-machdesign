# In plain words, part 2

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

### crossland_alpha

**In plain words:** Finds the one number that a fatigue check of the Crossland kind needs, from the twisting limit and the bending limit of a metal. Use it when you have both fatigue limits from a lab and want to check a shaft under changing loads.

### curved_beam_stress

**In plain words:** Gives the pull or push on the inner edge and on the outer edge of a bent beam, such as a crane hook, under a load and a bending moment. Use it because the inner edge of a bent beam takes more stress.

### neutral_radius_rectangle

**In plain words:** Finds how far from the centre of the bend the unstressed line runs inside a bent beam with a rectangular section. Use it for a hook or a clamp made from flat bar, before you work out its stress.

### neutral_radius_circle

**In plain words:** Finds how far from the centre of the bend the unstressed line runs inside a bent beam with a round section. Use it for a hook or a ring made from round rod, before you work out its stress.

### neutral_radius_trapezoid

**In plain words:** Finds how far from the centre of the bend the unstressed line runs inside a bent beam with a trapezoid section, which is wider at one edge than at the other. A triangle is also allowed. Use it for a hook with a tapered section.

### neutral_radius_t_section

**In plain words:** Finds how far from the centre of the bend the unstressed line runs inside a bent beam with a T-shaped section. Use it for a bent bracket with a flange and a web, before you work out its stress.

### curved_beam_eccentricity_rectangle

**In plain words:** Tells you how far the unstressed line of a bent flat bar lies from the centre of its section. It stays exact even when the bend is very gentle. Use it as the shift that the bent beam stress needs.

### curved_beam_eccentricity_circle

**In plain words:** Tells you how far the unstressed line of a bent round rod lies from the centre of its section. It stays exact even when the bend is very gentle. Use it as the shift that the bent beam stress needs for a round hook.

### interference_fit_pressure

**In plain words:** Finds how hard a hub squeezes a shaft when the shaft is a little too big for the hole. You give the size of the overlap, the sizes of both parts and their materials. Use it for a gear pressed onto a shaft.

### interference_fit_stresses

**In plain words:** Gives the stresses in a pressed shaft and its hub, at the contact and at the free faces. A solid shaft is allowed. Use it to check that neither part yields after you press a wheel onto an axle.

### interference_fit_capacity

**In plain words:** Tells you how big a pull along the shaft, and how big a turning force, a pressed joint can carry before it slips. Use it to check that a pulley pressed on a shaft will not spin on it.

### fillet_weld_group_stress

**In plain words:** Gives the highest stress in a group of corner welds that carry a force, a bending moment and a twist. Each weld is a line with a leg size. Use it to check a welded bracket that holds a load off to the side.

### power_screw_raise_torque

**In plain words:** Gives the turning force you must apply to lift a load with a power screw, such as a jack. It counts the friction in the thread and under the collar. Use it to size the handle or the motor.

### power_screw_lower_torque

**In plain words:** Gives the turning force needed to lower a load with a power screw. A negative answer means that the load turns the screw by itself and you must hold it back. Use it to see if a jack runs down alone.

### power_screw_efficiency

**In plain words:** Tells you what part of the work you put into a power screw comes out as lifting work. The rest is lost to friction. Use it to compare two screws or to size the motor of a lifting table.

### power_screw_self_locking

**In plain words:** Answers yes or no: does a power screw hold its load without help, so the load cannot turn it? It says yes when the friction of the thread is large enough. Use it for a jack that must not run down.

### clutch_torque_uniform_wear

**In plain words:** Gives the turning force that a friction clutch can pass when its plates are worn evenly. This is the usual case for a clutch that has been running for a while. Use it to size a clutch for a motor.

### clutch_torque_uniform_pressure

**In plain words:** Gives the turning force that a friction clutch can pass when its plates press evenly, as when they are new. The answer is a little higher than for worn plates. Use it to check a clutch that is new.

### exact

**In plain words:** Makes a number that has no uncertainty, such as the speed of light or a value you have set by definition. Use it when a value is a fixed fact and you do not want it to add any error to a result.

### by_key

**In plain words:** Looks up one named set of constants by its name and gives it back, or gives nothing when the name is not known. Use it when a user types the name of a data table and you must find the matching one.

### info

**In plain words:** Lists each setting of the library with its description, in a fixed order. Use it to build a settings screen or to print a help text that shows what a user can change.

### get

**In plain words:** Reads one setting by its name and gives its value. With a name that ends in a mark for the spread, it gives the spread of the value. It gives nothing for an unknown name. Use it to show the setting in force.

### set

**In plain words:** Changes one setting by its name and gives an error if the name is not known or the value is not allowed. When the settings are refused, they stay as they were. Use it to apply a value that a user typed.

### set_fraction

**In plain words:** Changes one setting to an exact fraction, written as a top number and a bottom number, with no uncertainty. A zero bottom number is refused. Use it when a setting is a ratio such as one third and you want it exact.

### set_named

**In plain words:** Picks one of the ready-made tables of constants for a setting, by the name of the table. An unknown name is refused. Use it to switch the whole group of physical constants to another published edition.

### validate

**In plain words:** Checks that every setting is a real number inside its allowed range. Use it after you have changed many settings, and before you start a large run, to catch a bad value early.

### named_set_value

**In plain words:** Gives one constant from a ready-made table, when you name the table and the constant. It gives nothing if either name is unknown. Use it to read a published value without changing your settings.

### helical_spring_direct_shear_factor

**In plain words:** Gives the small factor by which the twisting stress of a coil spring grows because the wire is also pushed straight across. You give how fat the coil is compared with its wire. Use it for a spring with a fat coil.

### helical_spring_stress

**In plain words:** Gives the shear stress in the wire of a coil spring under a load, with the standard correction for straight push. Use it to check that a valve spring or a suspension spring will not be overloaded.

### helical_spring_stress_k

**In plain words:** Gives the shear stress in the wire of a coil spring under a load, with a correction factor that you choose, such as one for the curve of the wire. It has no default. Use it when your rules need another factor.

### helical_spring_rate

**In plain words:** Tells you how much force a coil spring needs for each metre that it is pressed. A stiffer wire or fewer coils give a larger answer. Use it to pick a spring that gives the right push for a set travel.

### helical_spring_active_coils

**In plain words:** Counts the coils of a spring that can really bend, from the total count and the kind of ends. Coils that sit on the end do not bend. Use it before you work out the rate of a spring.

### helical_spring_solid_length

**In plain words:** Tells you how long a coil spring is when it is pressed flat, with all coils touching. It depends on the wire size, the coil count and the kind of ends. Use it to check that a spring does not hit its stop.

### helical_spring_surge_frequency

**In plain words:** Tells you the pace at which a wave of motion runs along a coil spring, in cycles each second. Use it to keep a fast valve spring from shaking in tune with the engine, which can make it fail.

### stress_transform_2d

**In plain words:** Gives the pulls and the sideways pushes on a flat piece again for a cut that is turned by an angle that you choose. Use it to see the load on a weld seam or a glue line that is not square to the load.

### mohr_circle_2d

**In plain words:** Gives the centre, the size, the two main stresses and the largest sideways push of a flat stress state, and the angle at which the main stresses act. Use it to find the worst direction in a loaded plate.

### stress_invariants_3d

**In plain words:** Gives three numbers that describe a stress state in a solid and do not change when you turn the axes. Use it to compare two stress states that are written in different directions, or as a first step to a failure check.

### principal_stresses_3d

**In plain words:** Gives the three main stresses of a solid, the pure pulls and pushes that remain when the sideways pushes are turned away, from large to small. It stays exact when two are close. Use it as the start of a failure check.

### octahedral_shear_stress

**In plain words:** Gives a single sideways stress that sums up the three main stresses in a solid. Use it to compare a complex load with a simple pull test of the same metal, in a yield check.

### von_mises_stress

**In plain words:** Gives one equal pull stress that has the same effect on a ductile metal as the full stress state. Use it to compare the stress in a part with the yield strength of its metal.

### tresca_stress

**In plain words:** Gives the gap between the largest and the smallest main stress. It is a cautious yield check for ductile metal. Use it when you want a safer answer than the von Mises stress, or a simple hand check.

### von_mises_safety_factor

**In plain words:** Tells you how many times the load could grow before a ductile part starts to yield, by the von Mises rule. It says no load when the stress is zero. Use it to approve a design that must not yield.

### tresca_safety_factor

**In plain words:** Tells you how many times the load could grow before a ductile part starts to yield, by the Tresca rule, which is more cautious. It says no load when all stresses are equal. Use it for a safe yield check.

### max_normal_stress_safety_factor

**In plain words:** Tells you how many times the load could grow before a brittle part breaks, by looking at the largest pull and the largest push on their own. Use it for a part of cast iron or glass.

### coulomb_mohr_safety_factor

**In plain words:** Tells you how many times the load could grow before a brittle part breaks, when its strength in pull and in push is not the same. It joins the two in one check. Use it for cast iron.

### modified_mohr_safety_factor

**In plain words:** Tells you how many times the load could grow before a brittle part breaks, with a check that fits test data of cast iron better than the plain Coulomb-Mohr one. Use it when a push is large next to the pull.

### new

**In plain words:** Makes a measured number from a value and its spread, which says how far the value may be off. A spread that is below zero or not a real number is refused. Use it to enter a reading with its error.

### value

**In plain words:** Gives the central value of a measured number, without its spread. Use it when you need the best single figure to print or to put into a plain calculation.

### std_dev

**In plain words:** Gives the spread of a measured number, that is the size of the error that goes with its value. An exact number has a spread of zero. Use it to print the error of a result next to the result.

### linear_from_log10

**In plain words:** Turns a number given on a log scale, with its spread, into a plain number with a low and a high limit. Use it when a lab gives a reading as a power of ten and you want a normal figure with its range.

### log10_from_linear

**In plain words:** Turns a plain number with its spread into a number on a log scale, with the spread in the same scale. The number must be above zero. Use it to print a wide-ranging reading, such as a particle count.
