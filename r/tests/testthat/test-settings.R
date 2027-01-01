# The root of the repository: the gate sets RICEMATH_REPO_ROOT; the tests that need spec/ skip without it.
root <- Sys.getenv("RICEMATH_REPO_ROOT", "")
unescape <- function(text) gsub("\\\\t", "\t", gsub("\\\\r", "\r", gsub("\\\\n", "\n", text)))

test_that("the defaults and the yaml round trip", {
  s <- settings()
  expect_s3_class(s, "ricemath_machdesign_settings")
  d <- describe_settings(s)
  expect_true(all(c("key", "value", "std_dev", "unit", "citation") %in% names(d)))
  expect_equal(d$value[d$key == "constants.speed_of_light"], 299792458)
  expect_match(settings_yaml(s), "machdesign")
  again <- settings_from_file({ f <- tempfile(); writeLines(settings_yaml(s), f); f })
  expect_identical(settings_yaml(again), settings_yaml(s))
})

test_that("settings are values: from_file and from_env leave the base alone", {
  s <- settings()
  f <- tempfile()
  writeLines(c("machdesign:", "  cone_half_angle: 0.5"), f)
  t <- settings_from_file(f, s)
  expect_false(identical(settings_yaml(t), settings_yaml(s)))
  expect_equal(describe_settings(t)$value[describe_settings(t)$key == "cone_half_angle"], 0.5)
  u <- settings_from_env(c(RICEMATH_MACHDESIGN_CONE_HALF_ANGLE = "0.6", OTHER = "x"), s)
  expect_equal(describe_settings(u)$value[describe_settings(u)$key == "cone_half_angle"], 0.6)
})

test_that("a missing file and a bad text are ricemath_machdesign_error with kind, argument and reason", {
  e <- expect_error(settings_from_file(file.path(tempdir(), "none.yml")), class = "ricemath_machdesign_error")
  expect_equal(e$kind, "File")
  f <- tempfile()
  writeLines(c("machdesign:", "  no_such_key: 1"), f)
  e <- expect_error(settings_from_file(f), class = "ricemath_machdesign_error")
  expect_equal(e$kind, "UnknownKey")
  expect_equal(e$line, 2L)
  expect_true(is.character(e$reason) && nzchar(e$argument))
})

test_that("a call uses the settings argument and the default settings", {
  base <- endurance_limit_estimate(600e6)
  expect_identical(endurance_limit_estimate(600e6, settings = settings()), base)
  old <- .rm_state$settings
  on.exit(.rm_state$settings <- old)
  set_default_settings(settings())
  expect_identical(endurance_limit_estimate(600e6), base)
})

test_that("the package reads the file of RICEMATH_CONFIG and the environment when it loads", {
  f <- tempfile()
  writeLines(c("machdesign:", "  cone_half_angle: 0.5"), f)
  script <- tempfile(fileext = ".R")
  writeLines(c("library(ricemathmachdesign, lib.loc = Sys.getenv('RM_TEST_LIB'))",
               "d <- describe_settings(); cat(d$value[d$key == 'cone_half_angle'])"), script)
  lib <- dirname(system.file(package = "ricemathmachdesign"))
  out <- system2(file.path(R.home("bin"), "Rscript"), script, stdout = TRUE,
                 env = c(paste0("RM_TEST_LIB=", lib), paste0("RICEMATH_CONFIG=", f)))
  expect_equal(as.numeric(out), 0.5)
  out <- system2(file.path(R.home("bin"), "Rscript"), script, stdout = TRUE,
                 env = c(paste0("RM_TEST_LIB=", lib), paste0("RICEMATH_CONFIG=", f), "RICEMATH_MACHDESIGN_CONE_HALF_ANGLE=0.6"))
  expect_equal(as.numeric(out), 0.6)
})

test_that("each case of spec/config_cases.tsv", {
  skip_if(!nzchar(root), "RICEMATH_REPO_ROOT is not set")
  lines <- readLines(file.path(root, "spec", "config_cases.tsv"))
  lines <- lines[nzchar(lines) & !startsWith(lines, "#")]
  seen <- 0L
  for (line in lines) {
    col <- strsplit(line, "\t", fixed = TRUE)[[1L]]
    col <- c(col, rep("", 5L - length(col)))
    text <- charToRaw(unescape(col[3L]))
    words <- strsplit(col[4L], " ")[[1L]]
    form <- if (col[2L] == "yaml") 0L else 1L
    if (words[1L] == "ok") {
      r <- .rm_apply(settings(), form, text)
      expect_equal(r$count, as.integer(words[2L]), info = col[1L])
      s <- r$settings
    } else {
      e <- tryCatch(.rm_apply(settings(), form, text), ricemath_machdesign_error = function(e) e)
      expect_s3_class(e, "ricemath_machdesign_error")
      expect_equal(e$kind, words[2L], info = col[1L])
      expect_equal(e$line, as.integer(words[3L]), info = col[1L])
      s <- settings()  # an error leaves the settings as they were: the checks read the defaults
    }
    for (pair in Filter(nzchar, strsplit(col[5L], ";", fixed = TRUE)[[1L]])) {
      kv <- strsplit(pair, "=", fixed = TRUE)[[1L]]
      nums <- as.numeric(strsplit(kv[2L], " ")[[1L]])
      got <- .rm_check(.Call(.C_rm_r_settings_get, unclass(s), kv[1L]))
      expect_equal(got, nums, info = paste(col[1L], kv[1L]))
    }
    seen <- seen + 1L
  }
  expect_gte(seen, 40L)
})

test_that("settings_validate, fingerprint, set_fraction and set_named work on a copy", {
  s <- settings()
  expect_true(settings_validate(s))
  fp <- settings_fingerprint(s)
  expect_match(fp, "^[0-9a-f]{16}$")
  expect_identical(settings_fingerprint(settings()), fp)
  e <- tryCatch(settings_set_fraction("no_such_key", 1, 2, s), ricemath_machdesign_error = function(e) e)
  expect_s3_class(e, "ricemath_machdesign_error")
  e <- tryCatch(settings_set_named("no_such_key", "x", s), ricemath_machdesign_error = function(e) e)
  expect_s3_class(e, "ricemath_machdesign_error")
  expect_identical(settings_fingerprint(s), fp)
})
