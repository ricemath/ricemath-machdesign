\name{settings}
\alias{settings}
\alias{settings_from_file}
\alias{settings_from_env}
\alias{set_default_settings}
\alias{settings_yaml}
\alias{describe_settings}
\alias{calibrations}
\alias{spring_end}
\alias{spring_hold}
\alias{bearing_kind}
\title{Settings of the calculations}
\description{The numbers that a paper fitted or chose are settings, not code. \code{settings()} gives the
defaults. When the package is loaded it reads the file of \code{RICEMATH_CONFIG} and the variables
\code{RICEMATH_MACHDESIGN_*}, and no other file. A settings object is never changed in place.}
\usage{
settings()
settings_from_file(path, base = NULL)
settings_from_env(environ = Sys.getenv(), base = NULL)
set_default_settings(settings)
settings_yaml(settings = NULL)
describe_settings(settings = NULL)
calibrations()
}
\arguments{
  \item{path}{A config file (section \code{machdesign}).}
  \item{base}{Settings to start from; default: the defaults.}
  \item{environ}{A named character vector.}
  \item{settings}{A settings object.}
}
\value{A settings object, config text, or a data frame (\code{describe_settings}).
An error is a condition of class \code{ricemath_machdesign_error} with the fields \code{kind},
\code{argument} and \code{reason}.}
