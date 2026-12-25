\name{ricemathsht}
\alias{Grid}
\alias{gauss_legendre_rings}
\alias{legendre_column}
\alias{legendre_value}
\alias{ring_weights}
\alias{coefficient_index}
\alias{grid_scratch_len}
\alias{synthesis_at}
\alias{synthesis}
\alias{analysis}
\alias{wigner_d}
\alias{rotate}
\alias{power_spectrum}
\alias{spin_column}
\alias{spin_value}
\alias{equal_area_rings}
\alias{equal_area_pixels}
\alias{spin_scratch_len}
\alias{spin_coefficient_index}
\alias{spin_synthesis}
\alias{spin_analysis}
\alias{spin_analysis_refined}
\alias{polar}
\alias{vector_work_len}
\alias{vector_synthesis}
\alias{gradient_field}
\alias{vector_analysis}
\alias{divergence}
\alias{vertical_curl}
\alias{laplacian}
\alias{inverse_laplacian}
\alias{gaussian_smooth}
\alias{wigner_3j}
\alias{wigner_3j_range}
\alias{wigner_3j_all}
\alias{clebsch_gordan}
\alias{gaunt}
\alias{mask_coupling}
\alias{bin_matrix}
\alias{bin_spectrum}
\alias{decouple_work_len}
\alias{decouple}
\alias{apodised_cap}
\alias{apodised_cap_work_len}
\alias{apodised_cap_spectrum}
\alias{ricemathsht}
\title{Spherical harmonic transforms}
\description{Transforms maps on a sphere, rotates coefficients and propagates uncertainties.}
\usage{
Grid(rings, count, longitudes = 0)
gauss_legendre_rings(count, precision = "f64")
legendre_column(m, cosine, count, precision = "f64")
legendre_value(m, degree, x, precision = "f64")
ring_weights(rings, precision = "f64")
coefficient_index(top, l, m, precision = "f64")
grid_scratch_len(grid, top, precision = "f64")
synthesis_at(coefficients, top, longitude, cosine, precision = "f64")
synthesis(coefficients, top, grid, std_dev = NULL, precision = "f64")
analysis(map, grid, top, std_dev = NULL, precision = "f64")
wigner_d(l, beta, precision = "f64")
rotate(coefficients, top, alpha, beta, gamma, std_dev = NULL, precision = "f64")
power_spectrum(coefficients, top, std_dev = NULL, precision = "f64")
spin_column(spin, m, theta, count, precision = "f64")
spin_value(spin, m, degree, theta, precision = "f64")
equal_area_rings(n_side, precision = "f64")
equal_area_pixels(n_side, precision = "f64")
spin_scratch_len(top, precision = "f64")
spin_coefficient_index(top, l, m, precision = "f64")
spin_synthesis(spin, coefficients, top, n_side, std_dev = NULL, precision = "f64")
spin_analysis(spin, map, n_side, top, std_dev = NULL, precision = "f64")
spin_analysis_refined(spin, map, n_side, top, iterations, precision = "f64")
polar(value, variance, precision = "f64")
}
\arguments{
\item{rings}{A ring family name for Grid, or a Grid for ring_weights.}
\item{count}{The number of rings or column values.}
\item{longitudes}{The number of longitudes per ring.}
\item{precision}{Either "f64" or "f32".}
\item{m}{An order; signed for spin functions.}
\item{cosine}{The cosine of colatitude, in [-1, 1].}
\item{degree}{The degree.}
\item{x}{The cosine of colatitude, in [-1, 1].}
\item{top}{The top degree.}
\item{l}{The degree.}
\item{grid}{A Grid value.}
\item{coefficients}{A vector of complex coefficients.}
\item{longitude}{Longitude in radians.}
\item{map}{A real map, or a complex map for spin functions.}
\item{std_dev}{NULL, one standard deviation, or one per real input part. Values must be finite and nonnegative.}
\item{beta}{An angle in radians.}
\item{alpha}{An Euler angle in radians.}
\item{gamma}{An Euler angle in radians.}
\item{spin}{An integer from -2 to 2.}
\item{theta}{Colatitude in radians.}
\item{n_side}{The equal-area grid size, from 1 to 4096.}
\item{iterations}{The nonnegative integer repeat count.}
\item{value}{One complex value.}
\item{variance}{Variance of the real part, variance of the imaginary part, and covariance.}
}
\value{Vectors or named lists. Scalar indices start at zero. With std_dev, transforms return values and uncertainties. Variances are flat real, imaginary and covariance triples.}
\details{Angles are radians. Map and coefficient units agree. Power and variances have squared units. Invalid inputs raise an R error with the C status and argument name. Scalar degrees are at most 16384; spin degrees at most 4096; rotation degrees at most 1024.}
\section{Functions}{
\strong{Grid}: Makes a ring grid from a family name and integer counts.
\cr
\strong{gauss_legendre_rings}: `count` is the number of rings. Returns a list with `cosines` and `weights`.
\cr
\strong{legendre_column}: `m` is the order; `cosine` is the colatitude cosine. `count` is the number of degrees. Returns a numeric vector.
\cr
\strong{legendre_value}: `m` is the order; `degree` is the degree; `x` is the colatitude cosine. Returns one number.
\cr
\strong{ring_weights}: `rings` is a Grid. Returns a list with `cosines` and `weights`.
\cr
\strong{coefficient_index}: `top` is the top degree; `l` is the degree; `m` is the order. Returns one zero-based index.
\cr
\strong{grid_scratch_len}: `grid` is a Grid; `top` is the top degree. Returns the number of real work slots.
\cr
\strong{synthesis_at}: `coefficients` is a complex vector; `top` is the top degree. `longitude` is radians; `cosine` is the colatitude cosine. Returns one real sample.
\cr
\strong{synthesis}: `coefficients` is a complex vector; `top` is the top degree; `grid` is a Grid. Returns a real map, with optional uncertainties as above.
\cr
\strong{analysis}: `map` is a real vector; `grid` is a Grid; `top` is the top degree. Returns complex coefficients, with optional variances as above.
\cr
\strong{wigner_d}: `l` is the degree; `beta` is radians. Returns a flat row-major matrix with `(2*l+1)^2` values.
\cr
\strong{rotate}: `coefficients` is a complex vector; `top` is the top degree. `alpha`, `beta` and `gamma` are Euler angles in radians. Returns a new complex vector, with optional variances as above.
\cr
\strong{power_spectrum}: `coefficients` is a complex vector; `top` is the top degree. Returns power for each degree, with optional standard uncertainties and noise bias as above.
\cr
\strong{spin_column}: `spin` is the spin; `m` is a signed order; `theta` is colatitude in radians. `count` is the number of values, starting at degree `max(abs(spin), abs(m))`. Returns a numeric vector.
\cr
\strong{spin_value}: `spin` is the spin; `m` is a signed order; `degree` is the degree; `theta` is colatitude in radians. Returns one number.
\cr
\strong{equal_area_rings}: `n_side` sets the grid size. Returns flat triples: colatitude cosine, pixel count, first longitude in radians.
\cr
\strong{equal_area_pixels}: `n_side` sets the grid size. Returns the integer count `12*n_side^2`.
\cr
\strong{spin_scratch_len}: `top` is the top degree. Returns the integer number of real work slots. Overflow raises an error.
\cr
\strong{spin_coefficient_index}: `top` is the top degree; `l` is the degree; `m` is a signed order. Returns one zero-based index.
\cr
\strong{spin_synthesis}: `spin` is the spin; `coefficients` is a complex vector; `top` is the top degree; `n_side` sets the grid size. Returns a complex pixel vector, with optional variances as above.
\cr
\strong{spin_analysis}: `spin` is the spin; `map` is a complex pixel vector; `n_side` sets the grid size; `top` is the top degree. Returns complex coefficients, with optional variances as above.
\cr
\strong{spin_analysis_refined}: The inputs are those of `spin_analysis`, plus the integer repeat count `iterations`. Returns complex coefficients after residual correction. There is no uncertainty argument.
\cr
\strong{polar}: `value` is one complex number; `variance` is a numeric triple. Returns amplitude, its standard deviation, phase in radians, and its standard deviation in radians.
\cr
}
\examples{
grid <- Grid("gauss_legendre", 1, 1)
stopifnot(identical(synthesis(c(0+0i), 0, grid), 0))
stopifnot(identical(analysis(c(0), grid, 0), 0+0i))
stopifnot(coefficient_index(2, 2, 1) == 4)
gauss_legendre_rings(1)
legendre_column(0, 0.5, 3)
legendre_value(0, 0, 0.5)
ring_weights(grid)
grid_scratch_len(grid, 0)
synthesis_at(c(0+0i), 0, 0, 0.5)
synthesis(c(0+0i), 0, grid, std_dev = 0)
analysis(c(0), grid, 0, std_dev = 0)
wigner_d(0, 0)
rotate(c(1+0i), 0, 0, 0, 0)
power_spectrum(c(1+0i), 0)
spin_column(0, 0, 0.5, 3)
spin_value(0, 0, 0, 0.5)
equal_area_rings(1)
equal_area_pixels(1)
spin_scratch_len(0)
spin_coefficient_index(0, 0, 0)
spin_synthesis(0, c(0+0i), 0, 1)
spin_analysis(0, rep(0+0i, 12), 1, 0)
spin_analysis_refined(0, rep(0+0i, 12), 1, 0, 1)
polar(3+4i, c(0.01, 0.01, 0))
}
