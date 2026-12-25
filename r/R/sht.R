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
#' Return the number of complex work slots of the vector functions. Invalid sizes give an error.
vector_work_len <- function(top, n_side, precision = "f64")
  .call("vector_work_len", list(top = top, n_side = n_side, out = 1), precision)$out
.vector_buffers <- function(top, n_side, precision) {
  .top(top, 4096)
  list(work = vector_work_len(top, n_side, precision),
       scratch = spin_scratch_len(top, precision))
}
#' Return a list with north and east parts of a wind map on the equal-area pixels.
#' The radius is the sphere radius in any length unit. Invalid inputs give an error.
vector_synthesis <- function(gradient, curl, top, radius, n_side, precision = "f64") {
  n <- 12 * n_side^2
  a <- c(list(gradient = gradient, curl = curl, top = top, radius = radius, n_side = n_side,
              north = n, east = n), .vector_buffers(top, n_side, precision))
  .call("vector_synthesis", a, precision)
}
#' Return a list with north and east parts of the gradient of a scalar field.
#' Invalid inputs give an error.
gradient_field <- function(coefficients, top, radius, n_side, precision = "f64") {
  n <- 12 * n_side^2
  a <- c(list(coefficients = coefficients, top = top, radius = radius, n_side = n_side,
              north = n, east = n), .vector_buffers(top, n_side, precision))
  .call("gradient_field", a, precision)
}
#' Return a list with gradient and curl coefficients of a wind map. The plain call comes first;
#' iterations sets the refinement count. Invalid inputs give an error.
vector_analysis <- function(north, east, n_side, top, radius, iterations = 0,
                            precision = "f64") {
  n <- .nc(.top(top, 4096))
  a <- c(list(north = north, east = east, n_side = n_side, top = top, radius = radius,
              iterations = iterations, gradient = n, curl = n),
         .vector_buffers(top, n_side, precision))
  .call("vector_analysis", a, precision)
}
.wind_scalar <- function(name, north, east, n_side, top, radius, iterations, precision) {
  n <- .nc(.top(top, 4096))
  a <- c(list(north = north, east = east, n_side = n_side, top = top, radius = radius,
              iterations = iterations, out = n), .vector_buffers(top, n_side, precision))
  .call(name, a, precision)$out
}
#' Return the coefficients of the divergence of a wind map. Invalid inputs give an error.
divergence <- function(north, east, n_side, top, radius, iterations = 0, precision = "f64")
  .wind_scalar("divergence", north, east, n_side, top, radius, iterations, precision)
#' Return the coefficients of the vertical curl of a wind map. Invalid inputs give an error.
vertical_curl <- function(north, east, n_side, top, radius, iterations = 0, precision = "f64")
  .wind_scalar("vertical_curl", north, east, n_side, top, radius, iterations, precision)
.diagonal <- function(name, coefficients, top, radius, std_dev, extra, precision) {
  a <- c(list(coefficients = coefficients, top = top, radius = radius), extra)
  if (is.null(std_dev)) return(.call(name, a, precision)$coefficients)
  a$std_dev <- std_dev
  a$uncertainty <- length(coefficients)
  .call(paste0(name, "_u"), a, precision)
}
#' Multiply each coefficient by the Laplace eigenvalue. Invalid inputs give an error.
laplacian <- function(coefficients, top, radius, std_dev = NULL, precision = "f64")
  .diagonal("laplacian", coefficients, top, radius, std_dev, list(), precision)
#' Divide each coefficient by the Laplace eigenvalue; degree 0 becomes zero.
#' Invalid inputs give an error.
inverse_laplacian <- function(coefficients, top, radius, std_dev = NULL, precision = "f64")
  .diagonal("inverse_laplacian", coefficients, top, radius, std_dev, list(), precision)
#' Smooth coefficients with a Gaussian of width sigma in radians. Invalid inputs give an error.
gaussian_smooth <- function(coefficients, top, radius, sigma, std_dev = NULL,
                            precision = "f64")
  .diagonal("gaussian_smooth", coefficients, top, radius, std_dev, list(sigma = sigma),
            precision)
#' Return one Wigner 3j symbol; a forbidden combination gives 0. Invalid inputs give an error.
wigner_3j <- function(j1, j2, j3, m1, m2, m3, precision = "f64")
  .call("wigner_3j", list(j1 = j1, j2 = j2, j3 = j3, m1 = m1, m2 = m2, m3 = m3, out = 1),
        precision)$out
#' Return the smallest j3 and the count of j3 values. Invalid inputs give an error.
wigner_3j_range <- function(j1, j2, m1, m2, precision = "f64")
  .call("wigner_3j_range", list(j1 = j1, j2 = j2, m1 = m1, m2 = m2, out = 2), precision)$out
#' Return a list with first (the smallest j3) and out (the symbol for each j3).
#' Invalid inputs give an error.
wigner_3j_all <- function(j1, j2, m1, m2, precision = "f64") {
  count <- wigner_3j_range(j1, j2, m1, m2, precision)[2]
  .call("wigner_3j_all", list(j1 = j1, j2 = j2, m1 = m1, m2 = m2, out = count, first = 1),
        precision)
}
#' Return one Clebsch-Gordan coefficient. Invalid inputs give an error.
clebsch_gordan <- function(j1, m1, j2, m2, j, m, precision = "f64")
  .call("clebsch_gordan", list(j1 = j1, m1 = m1, j2 = j2, m2 = m2, j = j, m = m, out = 1),
        precision)$out
#' Return the Gaunt coefficient of three spherical harmonics. Invalid inputs give an error.
gaunt <- function(l1, l2, l3, m1, m2, m3, precision = "f64")
  .call("gaunt", list(l1 = l1, l2 = l2, l3 = l3, m1 = m1, m2 = m2, m3 = m3, out = 1),
        precision)$out
#' Return the (top + 1)^2 mode-coupling matrix of a mask power spectrum, row by row.
#' Invalid inputs give an error.
mask_coupling <- function(w, top, precision = "f64") {
  .top(top, 1023)
  .call("mask_coupling", list(w = w, top = top, out = (top + 1)^2), precision)$out
}
#' Return a coupling matrix binned by degree edges. Invalid inputs give an error.
bin_matrix <- function(m, top, edges, precision = "f64") {
  .top(top, 1023)
  n <- max(length(edges) - 1, 0)
  .call("bin_matrix", list(m = m, top = top, edges = edges, out = n^2), precision)$out
}
#' Return a spectrum averaged over degree edges. Invalid inputs give an error.
bin_spectrum <- function(c, edges, precision = "f64")
  .call("bin_spectrum", list(c = c, edges = edges, out = max(length(edges) - 1, 0)),
        precision)$out
#' Return the number of double work slots of decouple. Invalid sizes give an error.
decouple_work_len <- function(n, precision = "f64")
  .call("decouple_work_len", list(n = n, out = 1), precision)$out
#' Solve the binned coupling matrix for the sky spectrum. An unsolvable matrix gives an error
#' that names k. With std_dev the result is a list with out and uncertainty.
decouple <- function(k, n, c, std_dev = NULL, precision = "f64") {
  a <- list(k = k, n = n, c = c, work = decouple_work_len(n, precision), out = n)
  if (is.null(std_dev)) return(.call("decouple", a, precision)$out)
  a$std_dev <- std_dev
  a$uncertainty <- n
  .call("decouple_u", a, precision)
}
#' Return the apodised cap mask at colatitude theta (radians). Invalid inputs give an error.
apodised_cap <- function(theta, radius, width, precision = "f64")
  .call("apodised_cap", list(theta = theta, radius = radius, width = width, out = 1),
        precision)$out
#' Return the number of double work slots of apodised_cap_spectrum.
apodised_cap_work_len <- function(top, precision = "f64")
  .call("apodised_cap_work_len", list(top = top, out = 1), precision)$out
#' Return the power spectrum of an apodised cap mask. Invalid inputs give an error.
apodised_cap_spectrum <- function(radius, width, top, precision = "f64") {
  .top(top, 1023)
  .call("apodised_cap_spectrum", list(radius = radius, width = width, top = top,
        work = apodised_cap_work_len(top, precision), out = top + 1), precision)$out
}
