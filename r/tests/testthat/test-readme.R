# Given each README example with an Output block, when it runs, then it prints the shown output.
test_that("README examples print the shown output", {
  root <- Sys.getenv("RICEMATH_SHT_ROOT", unset = "")
  path <- if (nzchar(root)) file.path(root, "r", "README.md") else file.path("..", "..", "README.md")
  skip_if_not(file.exists(path))
  text <- paste(readLines(path, warn = FALSE), collapse = "\n")
  hits <- regmatches(text, gregexpr("```r\n[^`]*```\n\nOutput:\n\n```text\n[^`]*```", text))[[1]]
  expect_gte(length(hits), 4)
  for (hit in hits) {
    code <- sub("(?s)^```r\n(.*?)```\n\nOutput:.*$", "\\1", hit, perl = TRUE)
    shown <- sub("(?s)^.*Output:\n\n```text\n(.*)```$", "\\1", hit, perl = TRUE)
    got <- paste0(paste(capture.output(eval(parse(text = code), envir = new.env())), collapse = "\n"), "\n")
    expect_identical(got, shown)
  }
})
