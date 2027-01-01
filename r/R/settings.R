# Settings: the object holds the bytes of the settings block of the C library. The text parser is the one of the library.

.rm_state <- new.env(parent = emptyenv())
.rm_env_prefix <- "RICEMATH_MACHDESIGN_"

.rm_settings <- function(raw) structure(raw, class = "ricemath_machdesign_settings")

.rm_read <- function(path) {
  tryCatch(readBin(path, "raw", file.size(path)),
           error = function(e) .rm_stop("File", path, conditionMessage(e), file = path),
           warning = function(w) .rm_stop("File", path, conditionMessage(w), file = path))
}

.rm_apply <- function(settings, form, text, value = NULL, file = NULL) {
  res <- .rm_check(.Call(.C_rm_r_settings_apply, unclass(settings), form, text, value), text = text, file = file)
  list(settings = .rm_settings(res[[1L]]), count = res[[2L]])
}

#' The default settings (a new object each time).
settings <- function() .rm_settings(.rm_check(.Call(.C_rm_r_settings_default)))

#' Defaults (or `base`), then the `machdesign` section of a file.
settings_from_file <- function(path, base = NULL) {
  .rm_apply(if (is.null(base)) settings() else base, 0L, .rm_read(path), file = path)$settings
}

#' Defaults (or `base`), then the variables `RICEMATH_MACHDESIGN_*` of `environ` (default: the environment).
settings_from_env <- function(environ = Sys.getenv(), base = NULL) {
  result <- if (is.null(base)) settings() else base
  for (name in sort(names(environ))) {
    if (startsWith(name, .rm_env_prefix)) {
      result <- .rm_apply(result, 2L, charToRaw(name), charToRaw(environ[[name]]))$settings
    }
  }
  result
}

#' Set the settings that a call uses when it gets no `settings` argument.
set_default_settings <- function(settings) {
  stopifnot(inherits(settings, "ricemath_machdesign_settings"))
  .rm_state$settings <- settings
  invisible(settings)
}

#' The settings as config text.
settings_yaml <- function(settings = .rm_state$settings) {
  rawToChar(.rm_check(.Call(.C_rm_r_settings_yaml, unclass(settings))))
}

# A data frame with the key, value, standard deviation, unit and citation of each setting in use.
describe_settings <- function(settings = .rm_state$settings) {
  info <- list()
  for (i in seq_len(.Call(.C_rm_r_settings_info, NULL)) - 1L) {
    one <- .rm_check(.Call(.C_rm_r_settings_info, i))
    info[[one[[1L]]]] <- one[2:3]
  }
  keys <- character()
  units <- citations <- character()
  field <- ""
  for (line in strsplit(settings_yaml(settings), "\n", fixed = TRUE)[[1L]][-1L]) {
    code <- sub("#.*$", "", line)
    comment <- trimws(sub("^[^#]*#?", "", line))
    name <- trimws(sub(":.*$", "", code))
    value <- trimws(sub("^[^:]*:", "", code))
    nested <- startsWith(code, "    ")
    if (!nested && !nzchar(value)) {
      field <- name
      next
    }
    key <- if (nested) paste0(field, ".", name) else name
    if (endsWith(key, "_sd") || name == "set") next
    meta <- info[[if (nested) field else name]]
    keys <- c(keys, key)
    units <- c(units, if (is.null(meta) || !nzchar(meta[[1L]])) "-" else meta[[1L]])
    citations <- c(citations, if (nzchar(comment)) comment else if (is.null(meta)) "" else meta[[2L]])
  }
  values <- t(vapply(keys, function(k) .rm_check(.Call(.C_rm_r_settings_get, unclass(settings), k)), numeric(2)))
  data.frame(key = keys, value = values[, 1L], std_dev = values[, 2L], unit = units, citation = citations,
             row.names = NULL, stringsAsFactors = FALSE)
}

#' @export
print.ricemath_machdesign_settings <- function(x, ...) {
  cat(settings_yaml(x))
  invisible(x)
}

# At load: the file of RICEMATH_CONFIG, then the variables RICEMATH_MACHDESIGN_*. No other file is read.
.onLoad <- function(libname, pkgname) {
  result <- settings()
  path <- Sys.getenv("RICEMATH_CONFIG", "")
  if (nzchar(path)) result <- settings_from_file(path, result)
  .rm_state$settings <- settings_from_env(base = result)
}

#' Check that all settings are finite and in range; TRUE, or an error.
settings_validate <- function(settings = .rm_state$settings) {
  .rm_check(.Call(.C_rm_r_settings_check, unclass(settings)))
}

#' The 64 bit FNV-1a fingerprint of the settings text, as 16 hex digits.
settings_fingerprint <- function(settings = .rm_state$settings) {
  .rm_check(.Call(.C_rm_r_settings_fingerprint, unclass(settings)))
}

#' A copy of the settings with `key` set to the exact fraction num / den.
settings_set_fraction <- function(key, num, den, settings = .rm_state$settings) {
  .rm_settings(.rm_check(.Call(.C_rm_r_settings_set_fraction, unclass(settings), key, num, den)))
}

#' A copy of the settings with the set field `key` set to the named set `set_key`.
settings_set_named <- function(key, set_key, settings = .rm_state$settings) {
  .rm_settings(.rm_check(.Call(.C_rm_r_settings_set_named, unclass(settings), key, set_key)))
}
