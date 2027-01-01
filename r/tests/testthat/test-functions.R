root <- Sys.getenv("RICEMATH_REPO_ROOT", "")
bits <- function(x) sprintf("%a", x)

test_that("reference rows of tests/data have the bits of the C call (the scalar entry) and the value of the oracle", {
  skip_if(!nzchar(root), "RICEMATH_REPO_ROOT is not set")
  seen <- 0L
  for (file in list.files(file.path(root, "tests", "data"), "\\.tsv$", full.names = TRUE)) {
    for (line in readLines(file)) {
      col <- strsplit(line, "\t", fixed = TRUE)[[1L]]
      if (length(col) < 3L || grepl(",", col[3L], fixed = TRUE)) next
      name <- sub("[0-9]+$", "", col[1L])
      if (!exists(name, asNamespace("ricemathmachdesign"), inherits = FALSE)) next
      fn <- get(name, asNamespace("ricemathmachdesign"))
      x <- suppressWarnings(as.numeric(strsplit(col[2L], ",", fixed = TRUE)[[1L]]))
      if (anyNA(x) || length(x) != length(formals(fn)) - 2L) next
      got <- do.call(fn, as.list(x))
      if (is.data.frame(got)) next
      raw <- .rm_check(.Call(.C_rm_r_call, name, unclass(settings()), NULL, NULL, as.list(x)))[[1L]]
      expect_identical(bits(got), bits(raw), info = col[1L])
      want <- as.numeric(col[3L])
      if (is.finite(want) && want != 0) expect_lt(abs(got - want) / abs(want), 1e-9, label = col[1L])
      seen <- seen + 1L
    }
  }
  expect_gt(seen, 60L)
})

test_that("von_mises_stress has the bits of the Rust call when the gate gives them", {
  skip_if(Sys.getenv("RICEMATH_RUST_BITS", "") == "", "RICEMATH_RUST_BITS is not set")
  hex <- function(x) paste(rev(as.character(writeBin(x, raw()))), collapse = "")
  rust <- strsplit(readLines(Sys.getenv("RICEMATH_RUST_BITS")), "\t", fixed = TRUE)
  rows <- readLines(file.path(root, "tests", "data", "stress.tsv"))
  expect_gt(length(rust), 0L)
  for (r in rust) {
    line <- rows[startsWith(rows, paste0(r[1L], "\t"))]
    x <- as.numeric(strsplit(strsplit(line, "\t")[[1L]][2L], ",")[[1L]])
    expect_identical(hex(do.call(von_mises_stress, as.list(x))), r[2L], info = r[1L])
  }
})

test_that("inputs are vectors and are recycled", {
  v <- von_mises_stress(c(1e8, 2e8, 3e8), 0, 0, 0, 0, 0)
  expect_equal(v, c(1e8, 2e8, 3e8))
  expect_length(bolt_torque(0.2, c(0.01, 0.02), 1000), 2L)
  expect_length(bolt_torque(numeric(0), 0.01, 1000), 0L)
})

test_that("std_dev gives an uncertain result; zero gives the plain value", {
  a <- bolt_torque(0.2, 0.01, 1000, std_dev = c(k = 0.02))
  expect_equal(a$value, 2)
  expect_equal(a$std_dev, 0.2)
  expect_true(is.na(a$warning))
  z <- bolt_torque(0.2, 0.01, 1000, std_dev = c(k = 0, d_m = 0, force_n = 0))
  expect_identical(bits(z$value), bits(bolt_torque(0.2, 0.01, 1000)))
  expect_equal(z$std_dev, 0)
  expect_error(bolt_torque(1, 1, 1, std_dev = c(nope = 1)), class = "ricemath_machdesign_error")
})

test_that("enumerations, keys and results with several values", {
  expect_equal(helical_spring_active_coils(spring_end[["SQUARED"]], 10), 8)
  expect_equal(helical_spring_active_coils("squared", 10), 8)
  expect_true(nzchar(calibrations()[["nasa_rp1123"]]))
  expect_gt(size_factor("nasa_rp1123", 0.02), 0)
  expect_error(size_factor("no_such_set", 0.02), class = "ricemath_machdesign_error")
  r <- mohr_circle_2d(1e8, 0, 2e7)
  expect_gt(r$sigma_1_pa, r$sigma_2_pa)
})

test_that("each function refuses an input that is not finite, with kind, argument and reason", {
  ns <- asNamespace("ricemathmachdesign")
  count <- 0L
  for (name in getNamespaceExports(ns)) {
    fn <- get(name, ns)
    if (!is.function(fn) || name %in% c("calibrations", "settings", "settings_from_file", "settings_from_env",
        "set_default_settings", "settings_yaml", "describe_settings", "settings_validate",
        "settings_fingerprint", "settings_set_fraction", "settings_set_named")) next
    args <- as.list(formals(fn))
    args <- args[!names(args) %in% c("settings", "std_dev")]
    values <- lapply(names(args), function(a) {
      if (a %in% c("end_type", "hold", "kind")) 0L else if (a == "set_key") "nasa_rp1123" else 1
    })
    values[[length(values)]] <- NaN
    e <- tryCatch(do.call(fn, values), ricemath_machdesign_error = function(e) e)
    expect_s3_class(e, "ricemath_machdesign_error")
    expect_true(is.character(e$kind) && nzchar(e$kind), info = name)
    expect_true(is.character(e$reason) && is.character(e$argument), info = name)
    count <- count + 1L
  }
  expect_gt(count, 60L)
})
