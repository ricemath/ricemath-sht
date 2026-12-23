numbers <- function(text) as.numeric(strsplit(text, ",", fixed = TRUE)[[1]])
complexes <- function(text) {
  a <- numbers(text)
  complex(real = a[seq(1, length(a), 2)], imaginary = a[seq(2, length(a), 2)])
}
flatten <- function(x) {
  if (is.list(x)) return(unlist(lapply(x, flatten), use.names = FALSE))
  if (is.complex(x)) return(as.vector(rbind(Re(x), Im(x))))
  as.numeric(x)
}
fixture_result <- function(name, a, precision) {
  n <- as.numeric(a[1])
  switch(name,
    gauss_legendre_rings = gauss_legendre_rings(n, precision),
    legendre_column = legendre_column(n, as.numeric(a[3]), as.numeric(a[2]) - n + 1, precision),
    legendre_value = legendre_value(n, as.numeric(a[2]), as.numeric(a[3]), precision),
    ring_weights = ring_weights(Grid(a[1], as.numeric(a[2])), precision)$weights,
    synthesis_at = synthesis_at(complexes(a[4]), n, as.numeric(a[2]), as.numeric(a[3]), precision),
    wigner_d = wigner_d(n, as.numeric(a[2]), precision),
    rotate = rotate(complexes(a[5]), n, as.numeric(a[2]), as.numeric(a[3]), as.numeric(a[4]), precision = precision),
    power_spectrum = power_spectrum(complexes(a[2]), n, precision = precision),
    spin_value = spin_value(n, as.numeric(a[2]), as.numeric(a[3]), as.numeric(a[4]), precision),
    equal_area_rings = equal_area_rings(n, precision),
    polar = polar(complex(real = n, imaginary = as.numeric(a[2])), as.numeric(a[3:5]), precision),
    stop("unknown fixture: ", name))
}

test_that("Given generated fixtures, When R calls the header, Then values agree", {
  source <- Sys.getenv("SHT_FIXTURES")
  rows <- read.delim(source, comment.char = "#", colClasses = "character", check.names = FALSE)
  expect_equal(length(unique(rows[["function"]])), 11)
  for (precision in c("f64", "f32")) {
    for (i in seq_len(nrow(rows))) {
      row <- rows[i, ]
      expect_equal(row$error, "")
      a <- strsplit(row$args, ";", fixed = TRUE)[[1]]
      got <- suppressWarnings(flatten(fixture_result(row[["function"]], a, precision)))
      want <- numbers(row$value)
      tolerance <- if (precision == "f32") 2e-4 else if (startsWith(row[["function"]], "legendre_")) 32768 * .Machine$double.eps else 1e-12
      expect_length(got, length(want))
      expect_true(all(abs(got - want) <= tolerance * if (is.na(row$scale) || row$scale == "") 1 else max(1, as.numeric(row$scale))),
                  info = paste(row[["function"]], row$args, precision))
    }
  }
})
