! Replay of the reference rows of tests/data (read in place): the rows whose name is the name of a call.
program test_reference
    use ricemath_machdesign
    use generated_cases, only: replay
    implicit none
    character(len=*), parameter :: files(6) = [character(len=17) :: 'stress.tsv', 'fatigue.tsv', 'mach_cbs.tsv', &
                                               'mach_drive.tsv', 'mach_fracture.tsv', 'mach_joint.tsv']
    character(len=*), parameter :: tab = achar(9)
    integer :: f, unit, ios, replayed, failed, skipped
    character(len=4000) :: line
    replayed = 0
    failed = 0
    skipped = 0
    do f = 1, size(files)
        open (newunit=unit, file='../tests/data/' // trim(files(f)), status='old', action='read', iostat=ios)
        if (ios /= 0) error stop 'cannot read ' // trim(files(f))
        do
            read (unit, '(a)', iostat=ios) line
            if (ios /= 0) exit
            call one_row(trim(line))
        end do
        close (unit)
    end do
    print '(a,i0,a,i0,a,i0,a)', 'reference rows: ', replayed, ' replayed, ', skipped, &
        ' without a call of the same name, ', failed, ' failed'
    if (replayed == 0) error stop 'no reference row was replayed'
    if (failed /= 0) error stop 'a reference row differs'

contains

    integer function count_items(text)
        character(len=*), intent(in) :: text
        integer :: i
        count_items = 1
        do i = 1, len(text)
            if (text(i:i) == ',') count_items = count_items + 1
        end do
    end function count_items

    subroutine one_row(row)
        character(len=*), intent(in) :: row
        integer :: t1, t2, t3, n, nx, ny, i, j
        character(len=:), allocatable :: name
        real(dp), allocatable :: x(:), y(:), want(:)
        logical :: handled, ok
        t1 = index(row, tab)
        if (t1 == 0) return
        t2 = t1 + index(row(t1 + 1:), tab)
        t3 = t2 + index(row(t2 + 1:), tab)
        if (t2 == t1 .or. t3 == t2) return
        name = row(:t1 - 1)
        n = len(name)
        do while (n > 0)
            if (name(n:n) < '0' .or. name(n:n) > '9') exit
            n = n - 1
        end do
        name = name(:n)
        nx = count_items(row(t1 + 1:t2 - 1))
        ny = count_items(row(t2 + 1:t3 - 1))
        allocate (x(nx), y(ny), want(ny))
        read (row(t1 + 1:t2 - 1), *, iostat=i) x
        if (i /= 0) then
            skipped = skipped + 1
            return
        end if
        read (row(t2 + 1:t3 - 1), *, iostat=j) want
        if (j /= 0) then
            skipped = skipped + 1
            return
        end if
        call replay(name, x, y, handled, ok)
        if (.not. handled) then
            skipped = skipped + 1
            return
        end if
        replayed = replayed + 1
        if (.not. ok) then
            failed = failed + 1
            print '(a)', 'call refused: ' // row(:t1 - 1)
            return
        end if
        do i = 1, ny
            if (abs(y(i) - want(i)) > 1.0e-9_dp * abs(want(i)) + 1.0e-300_dp) then
                failed = failed + 1
                print '(a,i0)', 'value differs: ' // row(:t1 - 1) // ' output ', i
            end if
        end do
    end subroutine one_row

end program test_reference
