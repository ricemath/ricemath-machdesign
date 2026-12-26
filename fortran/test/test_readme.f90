! The user page has the mark, the example (verbatim) and its output (verbatim).
program test_readme
    implicit none
    character(len=:), allocatable :: page, source, expected
    page = slurp('README.md')
    source = slurp('example/readme.f90')
    expected = slurp('example/readme.expected')
    if (index(page, '<!-- user-page -->') == 0) error stop 'the user page has no mark'
    if (index(page, trim_end(source)) == 0) error stop 'the example of the page differs from example/readme.f90'
    if (index(page, trim_end(expected)) == 0) error stop 'the output of the page differs from example/readme.expected'
    print '(a)', 'user page: mark, example and output ok'

contains

    function trim_end(text) result(t)
        character(len=*), intent(in) :: text
        character(len=:), allocatable :: t
        integer :: n
        n = len_trim(text)
        do while (n > 0)
            if (text(n:n) /= new_line('a')) exit
            n = n - 1
        end do
        t = text(:n)
    end function trim_end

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

end program test_readme
