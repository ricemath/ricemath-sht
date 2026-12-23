parity_cases <- function(precision) {
  g <- Grid("gauss_legendre", 3, 5)
  c <- c(1+0i, 2+0i, 3-0.5i)
  sc <- complex(real = 1:4, imaginary = -(0:3) / 3)
  sm <- complex(real = (0:11) / 7, imaginary = -(0:11) / 11)
  m <- (0:14) / 7
  list(
    gauss_legendre_rings = gauss_legendre_rings(3, precision),
    legendre_column = legendre_column(1, 0.3, 3, precision),
    legendre_value = legendre_value(1, 2, 0.3, precision),
    ring_weights = ring_weights(g, precision),
    coefficient_index = coefficient_index(1, 1, 1, precision),
    synthesis_at = synthesis_at(c, 1, 0.4, 0.3, precision),
    synthesis = synthesis(c, 1, g, precision = precision),
    analysis = analysis(m, g, 1, precision = precision),
    synthesis_u = synthesis(c, 1, g, 0.1, precision),
    analysis_u = analysis(m, g, 1, 0.1, precision),
    wigner_d = wigner_d(1, 0.2, precision),
    rotate = rotate(c, 1, 0.1, 0.2, 0.3, precision = precision),
    rotate_u = rotate(c, 1, 0.1, 0.2, 0.3, 0.1, precision),
    power_spectrum = power_spectrum(c, 1, precision = precision),
    power_spectrum_u = power_spectrum(c, 1, 0.1, precision),
    spin_column = spin_column(0, 0, 0.5, 3, precision),
    spin_value = spin_value(0, 0, 2, 0.5, precision),
    equal_area_rings = equal_area_rings(1, precision),
    spin_scratch_len = spin_scratch_len(1, precision),
    equal_area_pixels = equal_area_pixels(1, precision),
    spin_coefficient_index = spin_coefficient_index(1, 1, 0, precision),
    spin_synthesis = spin_synthesis(0, sc, 1, 1, precision = precision),
    spin_analysis = spin_analysis(0, sm, 1, 1, precision = precision),
    spin_analysis_refined = spin_analysis_refined(0, sm, 1, 1, 2, precision),
    spin_synthesis_u = spin_synthesis(0, sc, 1, 1, 0.1, precision),
    spin_analysis_u = spin_analysis(0, sm, 1, 1, 0.1, precision),
    polar = polar(3+4i, c(0.1, 0.2, 0.01), precision),
    grid_scratch_len = grid_scratch_len(g, 1, precision))
}

test_that("Given every header function, When called from R, Then C results agree", {
  rows <- strsplit(system2(Sys.getenv("SHT_ORACLE"), stdout = TRUE), " ", fixed = TRUE)
  expect_length(rows, 56)
  for (precision in c("f64", "f32")) {
    cases <- parity_cases(precision)
    expect_length(cases, 28)
    for (name in names(cases)) {
      key <- paste0(name, if (precision == "f32") "_f32" else "")
      row <- rows[[which(vapply(rows, function(x) x[1] == key, logical(1)))]]
      expect_equal(flatten(cases[[name]]), as.numeric(row[-1]), tolerance = 1e-15,
                   info = key)
    }
  }
})
