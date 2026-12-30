# In plain words, part 1

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

### batch_kernel

**In plain words:** Tells you which method the batch calls use to work through long lists of numbers. Read it when you want to log or check how a large run was done. This build answers scalar, which means one value at a time.

### bolt_stiffness

**In plain words:** Tells you how hard it is to stretch a bolt along its length, counting its smooth shank and its threaded part. Use it when you check how much a bolt stretches under a load.

### clamped_member_stiffness_with

**In plain words:** Tells you how hard it is to squeeze the plates that a bolt holds together, using the cone angle from your settings. Use it when a joint has one to eight layers and you want your own angle to apply.

### clamped_member_stiffness

**In plain words:** Tells you how hard it is to squeeze the plates that a bolt holds together, with the standard cone angle. Use it for a stack of layers of different thickness and material, such as a flange and a gasket.

### bolted_joint

**In plain words:** Finds how an outside pull is shared between a bolt and the plates it clamps. It also gives the bolt stress and how far you are from failure or from the plates coming apart. Use it to check a flange bolt.

### bolt_torque

**In plain words:** Gives the turning force to apply with a wrench so a bolt reaches a wanted pull. You must give the friction coefficient of your own thread and surface. Use it when you tighten a bolt to a set load.

### apply_yaml

**In plain words:** Reads settings from a text in the YAML form and changes the matching values. It counts the lines it used, and it changes nothing if one line is wrong. Use it to load a settings file.

### apply_env_text

**In plain words:** Reads settings from the text of an environment file, one setting on each line. It counts the lines it used, and it changes nothing if one line is wrong. Use it when your deployment keeps settings in such a file.

### apply_env_var

**In plain words:** Reads one setting from the name and value of one environment variable. It answers no when the name is not meant for this library. Use it to go through the variables of a running program.

### from_yaml

**In plain words:** Gives a full set of settings: the library defaults, changed by the lines of a YAML text. Use it when you start from a settings file and want one ready set in a single step.

### yaml

**In plain words:** Gives the whole set of settings as text that you can print or save. Reading the text back gives the same settings. Use it to keep a record of the settings behind a result.

### fingerprint

**In plain words:** Gives one short number that stands for a whole set of settings. Equal settings give equal numbers. Use it to stamp a report, so you can see later whether two runs used the same settings. It is not for security.

### hertz_sphere_contact

**In plain words:** Finds the size of the small round patch where a ball presses on another ball or on a flat plate, and how hard it presses there. Use it for a ball bearing or a ball on a plate.

### hertz_cylinder_contact

**In plain words:** Finds the width of the thin strip where a roller presses on another roller or on a flat plate, and how hard it presses there. Use it for a roller bearing, a wheel on a rail or a cam.

### shaft_diameter_de_goodman

**In plain words:** Finds how thick a round shaft must be so it does not fail from repeated bending and twisting. It uses the careful, safe design line. Use it when you size a shaft for a chosen safety margin.

### shaft_diameter_de_elliptic

**In plain words:** Finds how thick a round shaft must be so it does not fail from repeated bending and twisting. It uses a rounder line that gives a thinner shaft than the safe one. Use it when yield, not fatigue, is the limit.

### shaft_safety_factor_de_goodman

**In plain words:** Tells you how many times stronger than needed a given round shaft is, under repeated bending and twisting, by the careful, safe design line. Use it to check a shaft that you already have.

### shaft_safety_factor_de_elliptic

**In plain words:** Tells you how many times stronger than needed a given round shaft is, under repeated bending and twisting, by the rounder line. It gives a higher margin than the safe line. Use it to check a shaft that you already have.

### gear_tooth_bending_stress

**In plain words:** Finds the pull and push inside the root of a gear tooth when it carries the load, as if the tooth were a small beam. Use it to see if a tooth can snap off.

### gear_tooth_contact_stress

**In plain words:** Finds the pressure where two gear teeth touch and roll on each other. Use it to see if the faces of the teeth will wear or pit, and compare the answer with the surface strength of the steel.

### elastic_coefficient

**In plain words:** Gives one number that tells how two touching materials give way together under a press. Use it as the input of the gear tooth contact check, for example for a steel pinion on a steel gear.

### bearing_equivalent_radial_load

**In plain words:** Turns a side load and an end load on a bearing into one equal side load. It never answers less than the side load alone, and says so when it used that floor. Use it before you find bearing life.

### bearing_l10_life

**In plain words:** Tells you how many million turns a bearing lasts, with nine in ten bearings of its kind still working. You give the rating and the load. Use it when you know the life exponent yourself.

### bearing_exponent

**In plain words:** Gives the life exponent that your settings hold for a kind of bearing, ball or roller, with its uncertainty. Use it to see which number the bearing life calls will take from your settings.

### bearing_l10_life_with

**In plain words:** Tells you how many million turns a bearing lasts, with nine in ten still working. It takes the life exponent from your settings for a ball or a roller bearing. Use it when you want no exponent typed by hand.

### bearing_l10_hours

**In plain words:** Tells you how many hours a bearing lasts at a given speed, with nine in ten bearings still working. You give the life exponent. Use it to compare a bearing with the hours a machine must run.

### bearing_l10_hours_with

**In plain words:** Tells you how many hours a bearing lasts at a given speed, with nine in ten still working. It takes the life exponent from your settings for the kind of bearing. Use it to plan the service time of a machine.

### fraction

**In plain words:** Gives the exact number nearest to one whole number divided by another. It answers nothing when the bottom is zero or when a number is too big to keep exact. Use it to write a fixed constant without a rounded decimal.

### endurance_limit_estimate

**In plain words:** Gives a quick guess of the stress a steel part can take for ever under repeated loading, from its tensile strength. Use it early in a design, before you have a fatigue test of your steel.

### endurance_limit_estimate_with

**In plain words:** Gives the same quick guess of the endless-life stress of steel, but with the ratio and the cap from your settings. Use it when your company uses its own rule of thumb.

### size_factor

**In plain words:** Gives a number below or near one that lowers the fatigue strength of a larger shaft, because big parts hold more weak spots. Use it with a shaft diameter and a named set of values, such as the NASA one.

### surface_factor

**In plain words:** Gives a number, at most one, that lowers the fatigue strength for the finish of a surface, such as ground or rolled. You give the two numbers of your textbook edition. Use it when you correct a fatigue limit.

### marin_endurance_limit

**In plain words:** Lowers the fatigue limit of a test bar to the limit of the real part. It multiplies the factors you give, for surface, size, load, temperature and more, and lists which ones it used. Use it as the last step before a safety check.

### basquin_strength

**In plain words:** Gives the stress that a part can take for a chosen number of repeated loads between one thousand and one million. Use it when a part works for a limited life, such as a crane that has a fixed number of lifts.

### basquin_cycles

**In plain words:** Counts how many repeated loads a part takes before it fails, for a given swinging stress. It answers that no failure is expected when the stress is under the endurance limit. Use it to find the life of a part.

### modified_goodman

**In plain words:** Gives the safety margin of a part under a swinging load plus a steady load, against fatigue failure, by the straight line to the tensile strength. Use it for a careful check of a shaft or a spring.

### soderberg

**In plain words:** Gives the safety margin of a part under a swinging load plus a steady load, by the straight line to the yield strength. It is the most careful of the fatigue lines. Use it when a part must never yield.

### gerber

**In plain words:** Gives the safety margin of a part under a swinging load plus a steady load, by a curved line that fits test data of ductile metals better than a straight one. Use it when you want a less careful result.

### elliptic

**In plain words:** Gives the safety margin of a part under a swinging load plus a steady load, by a rounded curve that joins the fatigue limit to the yield strength. Use it when you want a result that also guards against yield.

### langer_first_cycle

**In plain words:** Tells you the margin against yielding in the very first load cycle, from the swinging and the steady stress. Use it as a second check after a fatigue line, to be sure the part does not bend at start-up.

### palmgren_miner_damage

**In plain words:** Adds up the share of life used by each different load block. A result of one means that the life is gone. Use it for a part that sees many load levels, such as a vehicle axle over a full route.

### fatigue_notch_factor

**In plain words:** Gives how much a notch, hole or sharp corner really weakens a part under repeated loads. It takes the full stress peak and how much the material feels it. Use it to correct the fatigue limit of a shaft with a groove.

### notch_sensitivity_peterson

**In plain words:** Tells you from zero to one how much of a notch's stress peak the material really feels, by the rule of Peterson. A sharper notch gives a higher number. Use it with a length that you take from a cited source.

### notch_sensitivity_neuber

**In plain words:** Tells you from zero to one how much of a notch's stress peak the material really feels, by the rule of Neuber. It is an alternative to the Peterson rule. Use it when your data source is given in the Neuber way.

### mode_i_stress_intensity

**In plain words:** Tells you how strongly a pulled crack concentrates stress at its tip. When this value reaches the toughness of the material, the crack runs. Use it to judge a flaw found in a pressure vessel or a plate.

### critical_crack_length

**In plain words:** Finds how long a crack may get before it runs through the part at a given stress. Use it to set the size of flaw that an inspection must find, for example in a plate under steady tension.

### paris_c_to_si

**In plain words:** Changes the crack growth constant of a table in millimetres and megapascals into metres and pascals. The result depends on the growth exponent too. Use it before you call the crack growth life with data from a handbook.

### paris_cycles

**In plain words:** Counts how many load cycles a crack needs to grow from a small size to a larger one, when the crack shape factor stays the same. Use it to plan how often to inspect a part.

### paris_cycles_with_geometry

**In plain words:** Counts how many load cycles a crack needs to grow from one size to another, when the shape factor changes as the crack grows. You give the shape as a function. Use it for a crack near an edge or a hole.

### sines_criterion

**In plain words:** Gives the safety margin of a part against fatigue under several stress directions at once, by the Sines rule, which counts the steady pressure part. Use it for a part with both bending and twisting.

### crossland_criterion

**In plain words:** Gives the safety margin of a part against fatigue under several stress directions at once, by the Crossland rule, which counts the highest pressure in the cycle. Use it when you compare with the Sines rule.

### sines_beta

**In plain words:** Gives the one base stress that the Sines rule needs, from the fatigue limit in fully reversed bending. Use it before you call the Sines safety margin, when you know only the bending limit.
