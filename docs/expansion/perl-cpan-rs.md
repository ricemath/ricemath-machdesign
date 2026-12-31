# CPAN archive and library discovery

The public Perl signatures are unchanged. Native discovery checks
`PLRMATHMACHDESIGN_LIB`, optional `Alien::RiceMath`, system library folders through
`FFI::CheckLib`, and the repository target folder, in that order.

The archive includes the generated calls, user page and both license texts.
The archive check builds and unpacks it in a temporary folder outside the
repository and runs its tests with the explicit library path. Repository-only
coverage, reference data and config replay tests skip there with a reason;
they still run in the repository gate. The user-page example runs in both places.

This task changes no numerical formulas; numerical accuracy is unchanged.
It adds no C library binary or hard Alien dependency to the archive.
The workflow tests before upload, checks the tag version, and skips an existing
MetaCPAN release. Upload remains restricted to the CPAN environment on tag pushes.
