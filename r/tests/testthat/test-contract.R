library(ricemathsht)

test_that("Given a scalar grid, When transformed, Then C conventions hold", {
  grid <- Grid("gauss_legendre", 3, 5)
  coefficients <- c(1+0i, 2+0i, 3-0.5i)
  samples <- synthesis(coefficients, 1, grid)
  expect_equal(analysis(samples, grid, 1), coefficients, tolerance = 1e-12)
  expect_equal(coefficient_index(2, 2, 1), 4)
  expect_equal(gauss_legendre_rings(1), list(cosines = 0, weights = 2))
})

test_that("Given rejected input, When called, Then R gets an error and continues", {
  expect_error(gauss_legendre_rings(0))
  expect_error(legendre_value(0, 0, 2), "x")
  expect_error(equal_area_pixels(0), "n_side")
  expect_error(spin_value(3, 0, 3, 0.5), "spin")
  expect_error(coefficient_index(-1, 0, 0), "top")
  expect_error(coefficient_index(1.5, 0, 0), "top")
  expect_error(synthesis(c(1+0i), 0, Grid("gauss_legendre", 1, 1), -1), "std_dev")
  expect_equal(wigner_d(0, 0), 1)
})

test_that("Given uncertainty arrays, When called, Then values and zero errors hold", {
  grid <- Grid("gauss_legendre", 3, 5)
  c <- c(1+0i, 2+0i, 3-0.5i)
  sc <- complex(real = 1:4, imaginary = -(0:3)/3)
  for (precision in c("f64", "f32")) {
    m <- synthesis(c, 1, grid, precision = precision)
    sm <- spin_synthesis(0, sc, 1, 1, precision = precision)
    calls <- list(
      function(u) synthesis(c, 1, grid, u, precision),
      function(u) analysis(m, grid, 1, u, precision),
      function(u) rotate(c, 1, 0.1, 0.2, 0.3, u, precision),
      function(u) power_spectrum(c, 1, u, precision),
      function(u) spin_synthesis(0, sc, 1, 1, u, precision),
      function(u) spin_analysis(0, sm, 1, 1, u, precision))
    sizes <- c(6, 15, 6, 6, 8, 24)
    for (i in seq_along(calls)) {
      f <- calls[[i]]
      base <- f(NULL)
      zero <- f(0)
      expect_identical(zero[[1]], base)
      expect_true(all(unlist(zero[-1]) == 0))
      expect_equal(f(rep(0.1, sizes[i])), f(0.1))
      expect_error(f(-0.1), "std_dev")
      expect_error(f(NaN), "std_dev")
      expect_error(f(c(0.1, 0.2)), "std_dev")
    }
  }
  expect_identical(c, c(1+0i, 2+0i, 3-0.5i))
})

test_that("Given invalid arrays and limits, When called, Then errors are recoverable", {
  expect_error(Grid("other", 1))
  expect_error(Grid("gauss_legendre", NA_real_))
  expect_error(legendre_column(0, Inf, 1), "cosine")
  expect_error(legendre_column(0, 0, 0), "count")
  expect_error(ring_weights(Grid("clenshaw_curtis", 1)))
  expect_error(synthesis(c(1+1i), 0, Grid("gauss_legendre", 1, 1)))
  expect_error(analysis(numeric(0), Grid("gauss_legendre", 1, 1), 0))
  expect_error(grid_scratch_len(Grid("gauss_legendre", 1, 1), 1))
  expect_error(wigner_d(1025, 0), "l")
  expect_error(rotate(1+0i, 1025, 0, 0, 0), "top")
  expect_error(power_spectrum(c(Inf+0i), 0))
  expect_error(spin_column(0, 0, NaN, 1))
  expect_error(spin_synthesis(0, c(1+0i), 4097, 1), "top")
  expect_error(spin_analysis(0, complex(0), 1, 0))
  expect_error(spin_analysis_refined(0, complex(12), 1, 0, -1), "iterations")
  expect_error(spin_coefficient_index(1, 1, 2), "m")
  expect_error(spin_scratch_len(2^63), "top")
  expect_error(polar(0+0i, c(1, 1, 0)))
  expect_error(polar(1+0i, c(1, 1)), "variance")
  expect_error(equal_area_rings(4097), "n_side")
  expect_equal(equal_area_pixels(1), 12)
})
