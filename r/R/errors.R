# Errors: a condition of class `ricemath_machdesign_error` with kind, argument and reason.

.rm_kinds <- c(`1` = "NullPointer", `2` = "Internal", `3` = "BadUtf8", `4` = "BadArgument", `5` = "LengthMismatch",
  `10` = "OutOfRange", `11` = "NotFinite", `12` = "BadSetting", `20` = "BadStdDev", `21` = "BadCorrelation",
  `22` = "Unavailable", `30` = "UnknownKey", `31` = "UnknownSet", `32` = "BadNumber", `33` = "OutOfRange",
  `34` = "NegativeStdDev", `35` = "BadSyntax", `36` = "TooDeep", `37` = "DuplicateKey", `38` = "DuplicateSection",
  `39` = "NotSupported", `99` = "Unknown")

.rm_stop <- function(kind, argument = "", reason = "", line = 0L, file = NULL, call = NULL) {
  text <- paste0(if (!is.null(file)) paste0(file, ": "), if (line > 0L) paste0("line ", line, ": "), kind,
                 if (nzchar(argument)) paste0(" (", argument, ")"), if (nzchar(reason)) paste0(": ", reason))
  stop(structure(class = c("ricemath_machdesign_error", "error", "condition"),
    list(message = text, call = call, kind = kind, argument = argument, reason = reason, line = line, file = file)))
}

# Return the value of a result list of the C shim, or raise the condition. `text` is the raw text that was parsed:
# for a config error the faulty bytes are the argument.
.rm_check <- function(res, text = NULL, file = NULL, call = NULL) {
  if (res$status == 0L) return(res$value)
  kind <- .rm_kinds[as.character(res$status)]
  kind <- if (is.na(kind)) "Unknown" else unname(kind)
  argument <- res$argument
  if (!is.null(text) && res$line > 0L && res$end > res$start) {
    argument <- rawToChar(text[(res$start + 1L):min(res$end, length(text))])
  }
  .rm_stop(kind, argument, res$reason, res$line, file, call)
}
