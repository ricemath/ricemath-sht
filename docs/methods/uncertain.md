# Methods: forms with a standard deviation for one real result

Convention: the value of a `_u` form is the plain result, bit for bit. The standard deviation is the first-order rule `s^2 = sum (df/dx_i s_i)^2` for independent inputs. Each slope is a central difference (`src/numeric_slope.rs`) that is accepted only when the slopes from the left and from the right and two step widths agree. At a corner, a step or an infinite slope the form returns an error, never a wrong number. An input with standard deviation 0 is not varied. A result of `Some` outside the domain at two standard deviations gives the warning `near_limit`. Whole-number inputs are exact.

## legendre_value_u

What it calculates: `legendre_value` with a standard deviation of `x`: `u = |dP/dx| s_x`. The rule is the definition above.

## apodised_cap_u

What it calculates: `apodised_cap` with standard deviations of `theta`, `radius` and `width`. The rule is the definition above.

## spin_value_u

What it calculates: `spin_value` with a standard deviation of `theta`. The rule is the definition above.

## synthesis_at_u

What it calculates: `synthesis_at` with standard deviations of `longitude` and `cosine`. The coefficients are exact. The rule is the definition above.
