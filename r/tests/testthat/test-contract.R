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
