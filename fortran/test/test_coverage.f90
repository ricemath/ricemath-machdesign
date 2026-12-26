! Coverage: each function of the C header has a call in the Fortran module, and each `_u` form has its generic form.
program test_coverage
    use ricemath_machdesign
    implicit none
    character(len=:), allocatable :: header, calls
    integer :: p, q, found, missing
    character(len=:), allocatable :: name
    header = slurp('../capi/include/ricemath_machdesign.h')
    calls = slurp('src/ricemath_machdesign_calls.f90')
    found = 0
    missing = 0
    p = 1
    do
        q = index(header(p:), 'int32_t rm_machdesign_')
        if (q == 0) exit
        p = p + q - 1 + len('int32_t rm_machdesign_')
        q = index(header(p:), '(')
        name = header(p:p + q - 2)
        if (name(1:min(9, len(name))) == 'settings_') cycle
        found = found + 1
        if (ends(name, '_u')) then
            if (.not. has(calls, 'subroutine ' // name(:len(name) - 2) // '_measured(')) call report(name)
        else if (ends(name, '_propagate')) then
            if (.not. has(calls, 'subroutine ' // name // '(')) call report(name)
        else if (ends(name, '_with') .and. has(header, 'int32_t rm_machdesign_' // name(:len(name) - 5) // '(')) then
            ! the form with settings has the name of the plain call and an optional `settings` argument
            if (.not. (has(calls, 'subroutine ' // name(:len(name) - 5) // '(') &
                       .or. has(calls, 'subroutine ' // name(:len(name) - 5) // '_real('))) call report(name)
        else
            if (.not. (has(calls, 'subroutine ' // name // '(') &
                       .or. has(calls, 'subroutine ' // name // '_real('))) call report(name)
        end if
    end do
    print '(a,i0,a,i0,a)', 'coverage: ', found, ' functions in the header, ', missing, ' without a Fortran call'
    if (found == 0) error stop 'no function found in the C header'
    if (missing /= 0) error stop 'a function of the C header has no Fortran call'
    if (.not. has(calls, 'interface')) error stop 'no generic interface'

contains

    function slurp(path) result(text)
        character(len=*), intent(in) :: path
        character(len=:), allocatable :: text
        integer :: unit, ios, n
        open (newunit=unit, file=path, access='stream', form='unformatted', status='old', action='read', iostat=ios)
        if (ios /= 0) error stop 'cannot open ' // path
        inquire (unit=unit, size=n)
        allocate (character(len=n) :: text)
        read (unit) text
        close (unit)
    end function slurp

    logical function has(text, part)
        character(len=*), intent(in) :: text, part
        has = index(text, part) > 0
    end function has

    logical function ends(text, tail)
        character(len=*), intent(in) :: text, tail
        ends = .false.
        if (len(text) >= len(tail)) ends = text(len(text) - len(tail) + 1:) == tail
    end function ends

    subroutine report(what)
        character(len=*), intent(in) :: what
        missing = missing + 1
        print '(a)', 'no Fortran call for ' // what
    end subroutine report

end program test_coverage
