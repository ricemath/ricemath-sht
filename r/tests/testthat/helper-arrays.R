flatten <- function(x) {
  if (is.list(x)) return(unlist(lapply(x, flatten), use.names = FALSE))
  if (is.complex(x)) return(as.vector(rbind(Re(x), Im(x))))
  as.numeric(x)
}
