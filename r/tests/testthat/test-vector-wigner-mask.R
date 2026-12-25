library(ricemathsht)

# The reference files of tests/fixtures/ are read in place; check.sh sets SHT_FIXTURES.
fixture_rows <- function(file, name) {
  dir <- dirname(Sys.getenv("SHT_FIXTURES"))
  lines <- readLines(file.path(dir, file))[-(1:2)]
  cols <- strsplit(lines, "\t", fixed = TRUE)
  cols <- Filter(function(c) c[1] == name, cols)
  lapply(cols, function(c) list(args = strsplit(c[2], ";", fixed = TRUE)[[1]], value = c[4]))
}
nums <- function(x) as.numeric(strsplit(x, ",", fixed = TRUE)[[1]])

test_that("Given the Wigner rows, When computed, Then values agree within 1e-14", {
  for (r in fixture_rows("wigner.tsv", "w3j_big"))
    expect_lt(abs(do.call(wigner_3j, as.list(as.numeric(r$args))) - as.numeric(r$value)), 1e-14)
  for (r in fixture_rows("wigner.tsv", "gaunt"))
    expect_lt(abs(do.call(gaunt, as.list(as.numeric(r$args))) - as.numeric(r$value)), 1e-14)
  for (r in fixture_rows("wigner.tsv", "cg"))
    expect_lt(abs(do.call(clebsch_gordan, as.list(as.numeric(r$args))) - as.numeric(r$value)), 1e-14)
  for (r in fixture_rows("wigner.tsv", "w3j_all")) {
    a <- as.numeric(r$args)
    got <- wigner_3j_all(a[1], a[2], a[3], a[4])
    expect_equal(got$first, wigner_3j_range(a[1], a[2], a[3], a[4])[1])
    expect_lt(max(abs(got$out - nums(r$value))), 1e-14)
  }
})

test_that("Given the mask rows, When computed, Then matrix and solution agree", {
  for (r in fixture_rows("masked.tsv", "mask_m"))
    expect_lt(max(abs(mask_coupling(nums(r$args[2]), as.numeric(r$args[1])) - nums(r$value))), 1e-12)
  for (r in fixture_rows("masked.tsv", "mask_solve"))
    expect_lt(max(abs(decouple(nums(r$args[2]), as.numeric(r$args[1]), nums(r$args[3])) -
                      nums(r$value))), 1e-13)
})

test_that("Given vector input, When transformed, Then sizes and values hold", {
  expect_equal(vector_work_len(1, 1), 32)
  zero <- rep(0+0i, 3)
  wind <- vector_synthesis(zero, zero, 1, 1, 1)
  expect_equal(c(length(wind$north), length(wind$east)), c(12, 12))
  expect_equal(length(vector_analysis(wind$north, wind$east, 1, 1, 1)$gradient), 3)
  expect_equal(Re(laplacian(c(0+0i, 1+0i, 0+0i), 1, 2)[2]), -0.5, tolerance = 1e-12)
})

test_that("Given invalid input, When called, Then the error names the argument", {
  expect_error(gaunt(2000, 1, 1, 0, 0, 0), "l1")
  expect_error(wigner_3j(1, 1, 5000, 0, 0, 0), "j3")
  expect_error(mask_coupling(1, 5000), "top")
  expect_error(decouple(0, 1, 1), "k")
})
