# The one routine behind each generated function.

.rm_enum <- function(value, table) {
  if (is.character(value) && length(value) == 1L && toupper(value) %in% names(table)) {
    return(unname(table[[toupper(value)]]))
  }
  if (is.numeric(value) && length(value) == 1L) return(as.integer(value))
  .rm_stop("BadArgument", deparse(substitute(value)), "a name or a number of the enumeration is needed")
}

# Standard deviations of the inputs: NULL, a numeric vector or a list; by argument name, or in the order of the inputs.
.rm_sds <- function(std_dev, argnames, n_inputs) {
  sds <- rep(list(0), n_inputs)
  if (is.null(names(std_dev))) {
    if (length(std_dev) != n_inputs) {
      .rm_stop("BadArgument", "std_dev", paste0("an unnamed std_dev needs ", n_inputs, " entries"))
    }
    given <- as.list(std_dev)
  } else {
    unknown <- setdiff(names(std_dev), argnames)
    if (length(unknown)) .rm_stop("BadArgument", unknown[[1L]], "std_dev names an argument that does not exist")
    given <- std_dev
  }
  for (i in seq_len(n_inputs)) {
    value <- if (is.null(names(std_dev))) given[[i]] else if (argnames[[i]] %in% names(given)) given[[argnames[[i]]]]
    if (!is.null(value)) sds[[i]] <- as.numeric(value)
  }
  sds
}

.rm_invoke <- function(name, inputs, outs, argnames, lead, key, settings, std_dev, has_u) {
  inputs <- lapply(inputs, as.numeric)
  call <- sys.call(-1L)
  if (!is.null(std_dev)) {
    if (!has_u) .rm_stop("Unavailable", name, "this function has no form with uncertain numbers", call = call)
    res <- .rm_check(.Call(.C_rm_r_call_u, name, inputs, .rm_sds(std_dev, argnames, length(inputs))), call = call)
    kinds <- c("near_limit", "outside_calibration")
    warning <- ifelse(res[[3L]] > 0L, paste0(kinds[pmax(res[[3L]], 1L)], ": ", res[[4L]]), NA_character_)
    return(list(value = res[[1L]], std_dev = res[[2L]], warning = warning))
  }
  if (is.null(settings)) settings <- .rm_state$settings
  if (!is.null(key)) key <- as.character(key)
  res <- .rm_check(.Call(.C_rm_r_call, name, unclass(settings), lead, key, inputs), call = call)
  if (length(res) == 1L) return(res[[1L]])
  names(res) <- outs
  as.data.frame(res)
}
