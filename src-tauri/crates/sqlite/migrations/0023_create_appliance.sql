-- The appliances of the venue in Profitability (CPT-11.2, CPT-11.8): a main machine whose energy
-- is computed per step, such as an oven, with its rated power and its utilisation. No appliance is
-- deleted in M2 (Q-1105). The identifiers are UUIDs written in lower case with hyphens, checked by
-- their shape as in the table `article`.
--
-- An appliance has a name, which belongs to one appliance whatever its accents and the case of its
-- letters: `folded_name` is the name as the application folds it for a search (without its
-- accents, in lower case, its ligatures as two letters), never `lower()` of SQLite, and the table
-- refuses a second one itself, as the table `fixed_charge` does.
--
-- The rated power, in kW, and the utilisation, in percent, are each kept as the table `article`
-- keeps a ratio, its numerator digits alone with one of them not zero, so both are above zero;
-- that the utilisation is 100 % at most is held by the application, which reads a row above it as
-- a corrupted one.
CREATE TABLE appliance (
  id TEXT PRIMARY KEY NOT NULL,
  name TEXT NOT NULL,
  folded_name TEXT NOT NULL CONSTRAINT appliance_folded_name_unique UNIQUE,
  power_numerator TEXT NOT NULL,
  power_denominator TEXT NOT NULL,
  utilisation_numerator TEXT NOT NULL,
  utilisation_denominator TEXT NOT NULL,
  CONSTRAINT appliance_id_a_uuid CHECK (
    length(id) = 36
    AND substr(id, 9, 1) = '-'
    AND substr(id, 14, 1) = '-'
    AND substr(id, 19, 1) = '-'
    AND substr(id, 24, 1) = '-'
    AND replace(id, '-', '') NOT GLOB '*[^0-9a-f]*'
  ),
  CONSTRAINT appliance_name_not_empty CHECK (name <> '' AND folded_name <> ''),
  CONSTRAINT appliance_power_denominator_above_zero CHECK (
    length(power_denominator) BETWEEN 1 AND 40
    AND power_denominator NOT GLOB '*[^0-9]*'
    AND power_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT appliance_power_above_zero CHECK (
    length(power_numerator) BETWEEN 1 AND 40
    AND power_numerator NOT GLOB '*[^0-9]*'
    AND power_numerator GLOB '*[1-9]*'
  ),
  CONSTRAINT appliance_utilisation_denominator_above_zero CHECK (
    length(utilisation_denominator) BETWEEN 1 AND 40
    AND utilisation_denominator NOT GLOB '*[^0-9]*'
    AND utilisation_denominator GLOB '*[1-9]*'
  ),
  CONSTRAINT appliance_utilisation_above_zero CHECK (
    length(utilisation_numerator) BETWEEN 1 AND 40
    AND utilisation_numerator NOT GLOB '*[^0-9]*'
    AND utilisation_numerator GLOB '*[1-9]*'
  )
) STRICT;
