# Angles are radians. Indices returned by the C library start at zero.
.call <- function(name, args, precision) {
  precision <- match.arg(precision, c("f64", "f32"))
  suffix <- if (precision == "f32") "_f32" else ""
  symbol <- get(paste0("sht_", name, suffix), envir = asNamespace("ricemathsht"))
  result <- .Call(symbol, args)
  result[c("scratch", "residual", "delta")] <- NULL
  result
}
.bound <- function(x, name, maximum, minimum = 0) {
  if (!is.numeric(x) || length(x) != 1 || !is.finite(x) ||
      x != floor(x) || x < minimum || x > maximum)
    stop(name, " is outside its integer range", call. = FALSE)
  x
}
.top <- function(top, maximum = 16384) .bound(top, "top", maximum)
.nc <- function(top) (top + 1) * (top + 2) / 2
#' Make a ring grid. Counts are integers; the result names the grid fields.
#' Invalid ring names or counts give an error. See the package example.
Grid <- function(rings, count, longitudes = 0) {
  families <- c("gauss_legendre", "clenshaw_curtis", "fejer", "driscoll_healy")
  kind <- match(rings, families)
  if (length(kind) != 1 || is.na(kind)) stop("unknown ring family", call. = FALSE)
  list(kind = kind - 1, count = .bound(count, "count", 65535, 1),
       longitudes = .bound(longitudes, "longitudes", 2147483647))
}
#' Return dimensionless ring cosines and weights. Invalid counts give an error.
gauss_legendre_rings <- function(count, precision = "f64") {
  count <- .bound(count, "count", 65535, 1)
  .call("gauss_legendre_rings", list(cosines = count, weights = count), precision)
}
#' Return dimensionless latitude functions from degree m. Invalid inputs give an error.
legendre_column <- function(m, cosine, count, precision = "f64") {
  .bound(m, "m", 16384)
  .bound(count, "count", 16385 - m, 1)
  .call("legendre_column", list(m = m, cosine = cosine, out = count), precision)$out
}
#' Return one dimensionless latitude value. Invalid degrees or x give an error.
legendre_value <- function(m, degree, x, precision = "f64")
  .call("legendre_value", list(m = m, degree = degree, x = x, out = 1), precision)$out
#' Return dimensionless cosines and weights for a Grid. Invalid grids give an error.
ring_weights <- function(rings, precision = "f64") {
  .bound(rings$count, "count", 65535, 1)
  .call("ring_weights", list(rings = rings, cosines = rings$count, weights = rings$count), precision)
}
#' Return the zero-based scalar coefficient index. Invalid degrees give an error.
coefficient_index <- function(top, l, m, precision = "f64")
  .call("coefficient_index", list(top = top, l = l, m = m, out = 1), precision)$out
#' Return the number of real scratch slots. Invalid grids or degrees give an error.
grid_scratch_len <- function(grid, top, precision = "f64")
  .call("grid_scratch_len", list(grid = grid, top = top, out = 1), precision)$out
#' Return a real sample in coefficient units. Longitude is radians. Invalid inputs give an error.
synthesis_at <- function(coefficients, top, longitude, cosine, precision = "f64")
  .call("synthesis_at", list(coefficients = coefficients, top = top, longitude = longitude,
                           cosine = cosine, out = 1), precision)$out
#' Return a real map, or a list with map and standard uncertainties. Invalid inputs give an error.
synthesis <- function(coefficients, top, grid, std_dev = NULL, precision = "f64") {
  .top(top)
  scratch <- grid_scratch_len(grid, top, precision)
  n <- grid$count * grid$longitudes
  a <- list(coefficients = coefficients, top = top, grid = grid, map = n, scratch = scratch)
  if (is.null(std_dev)) return(.call("synthesis", a, precision)$map)
  a$std_dev <- std_dev
  a$uncertainty <- n
  .call("synthesis_u", a, precision)
}
#' Return complex coefficients, or coefficients and variance triples. Invalid inputs give an error.
analysis <- function(map, grid, top, std_dev = NULL, precision = "f64") {
  .top(top)
  n <- .nc(top)
  a <- list(map = map, grid = grid, top = top, coefficients = n,
            scratch = grid_scratch_len(grid, top, precision))
  if (is.null(std_dev)) return(.call("analysis", a, precision)$coefficients)
  a$std_dev <- std_dev
  a$variance <- n
  .call("analysis_u", a, precision)
}
#' Return a flat row-major Wigner matrix. Beta is radians. Invalid inputs give an error.
wigner_d <- function(l, beta, precision = "f64") {
  .bound(l, "l", 1024)
  .call("wigner_d", list(l = l, beta = beta, out = (2 * l + 1)^2), precision)$out
}
#' Rotate complex coefficients. Angles are radians. Invalid inputs give an error.
rotate <- function(coefficients, top, alpha, beta, gamma, std_dev = NULL, precision = "f64") {
  .top(top, 1024)
  a <- list(coefficients = coefficients, top = top, alpha = alpha, beta = beta,
            gamma = gamma, scratch = (2 * top + 1)^2 + 2 * (top + 1))
  if (is.null(std_dev)) return(.call("rotate", a, precision)$coefficients)
  a$std_dev <- std_dev
  a$uncertainty <- length(coefficients)
  .call("rotate_u", a, precision)
}
#' Return power in squared coefficient units, with optional uncertainty and noise bias.
#' Invalid coefficients or standard deviations give an error.
power_spectrum <- function(coefficients, top, std_dev = NULL, precision = "f64") {
  .top(top)
  a <- list(coefficients = coefficients, top = top, out = top + 1)
  if (is.null(std_dev)) return(.call("power_spectrum", a, precision)$out)
  a$std_dev <- std_dev
  a$uncertainty <- a$noise_bias <- top + 1
  .call("power_spectrum_u", a, precision)
}
#' Return dimensionless spin latitude values. Theta is radians. Invalid inputs give an error.
spin_column <- function(spin, m, theta, count, precision = "f64") {
  .bound(count, "count", 4097, 1)
  .call("spin_column", list(spin = spin, m = m, theta = theta, out = count), precision)$out
}
#' Return one dimensionless spin value. Theta is radians. Invalid inputs give an error.
spin_value <- function(spin, m, degree, theta, precision = "f64")
  .call("spin_value", list(spin = spin, m = m, degree = degree, theta = theta, out = 1), precision)$out
#' Return flat triples: cosine, pixel count, first longitude in radians.
#' Invalid n_side gives an error.
equal_area_rings <- function(n_side, precision = "f64") {
  equal_area_pixels(n_side, precision)
  .call("equal_area_rings", list(n_side = n_side, out = 3 * (4 * n_side - 1)), precision)$out
}
#' Return the equal-area pixel count. Invalid n_side gives an error.
equal_area_pixels <- function(n_side, precision = "f64")
  .call("equal_area_pixels", list(n_side = n_side, out = 1), precision)$out
#' Return the number of real spin scratch slots. Overflow gives an error.
spin_scratch_len <- function(top, precision = "f64")
  .call("spin_scratch_len", list(top = top, out = 1), precision)$out
#' Return the zero-based signed-order coefficient index. Invalid degrees give an error.
spin_coefficient_index <- function(top, l, m, precision = "f64")
  .call("spin_coefficient_index", list(top = top, l = l, m = m, out = 1), precision)$out
#' Return complex equal-area pixels, with optional variance triples. Invalid inputs give an error.
spin_synthesis <- function(spin, coefficients, top, n_side, std_dev = NULL, precision = "f64") {
  .top(top, 4096)
  n <- equal_area_pixels(n_side, precision)
  a <- list(spin = spin, coefficients = coefficients, top = top, n_side = n_side,
            map = n, scratch = spin_scratch_len(top, precision))
  if (is.null(std_dev)) return(.call("spin_synthesis", a, precision)$map)
  a$std_dev <- std_dev
  a$variance <- n
  .call("spin_synthesis_u", a, precision)
}
#' Return complex spin coefficients, with optional variance triples. Invalid inputs give an error.
spin_analysis <- function(spin, map, n_side, top, std_dev = NULL, precision = "f64") {
  .top(top, 4096)
  equal_area_pixels(n_side, precision)
  n <- (top + 1)^2
  a <- list(spin = spin, map = map, n_side = n_side, top = top,
            coefficients = n, scratch = spin_scratch_len(top, precision))
  if (is.null(std_dev)) return(.call("spin_analysis", a, precision)$coefficients)
  a$std_dev <- std_dev
  a$variance <- n
  .call("spin_analysis_u", a, precision)
}
#' Return spin coefficients after residual correction. Invalid inputs give an error.
spin_analysis_refined <- function(spin, map, n_side, top, iterations, precision = "f64") {
  .top(top, 4096)
  n <- equal_area_pixels(n_side, precision)
  .call("spin_analysis_refined", list(spin = spin, map = map, n_side = n_side,
        top = top, iterations = iterations, coefficients = (top + 1)^2,
        residual = n, delta = (top + 1)^2, scratch = spin_scratch_len(top, precision)), precision)$coefficients
}
#' Return amplitude, amplitude uncertainty, phase and phase uncertainty. Phase is radians.
#' Invalid complex variance gives an error.
polar <- function(value, variance, precision = "f64")
  .call("polar", list(value = value, variance = variance, out = 1), precision)$out
