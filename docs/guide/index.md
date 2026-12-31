# Guides

Each task guide has complete Rust and Python examples.
The tests run both programs and compare their results with the page.
See [installation](../../README.md#install) before you run them.

- [Choose a ring grid](choose-a-ring-grid.md): get ring positions and integration weights.
- [Make a map](make-a-map.md): turn coefficients into real samples.
- [Recover coefficients](recover-coefficients.md): find the wave patterns in a measured map.
- [Measure power](measure-power.md): get the mean squared coefficient at each degree.
- [Turn a map](turn-a-map.md): rotate coefficients to a new orientation.
- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): carry independent measurement errors through a call.

## Which function do I need?

| Question or other name | Function | Guide |
|---|---|---|
| Where are the rings? Quadrature nodes and weights? | `gauss_legendre_rings`, `ring_weights` | [Choose a ring grid](choose-a-ring-grid.md) |
| How do I make samples? Inverse spherical harmonic transform? | `synthesis`, `synthesis_at` | [Make a map](make-a-map.md) |
| What patterns are in my map? Forward spherical harmonic transform? | `analysis` | [Recover coefficients](recover-coefficients.md) |
| How strong is each angular scale? Angular power spectrum, C_l? | `power_spectrum` | [Measure power](measure-power.md) |
| How do I change orientation? Euler rotation? | `rotate` | [Turn a map](turn-a-map.md) |
| How do measurement errors affect results? Standard deviation? | `analysis_u`, `synthesis_u`, `polar` | [Numbers with an uncertainty](numbers-with-an-uncertainty.md) |

See the [function list](../pages/functions.md) for the other operations.
