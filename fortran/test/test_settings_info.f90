! Replay the metadata of spec/settings.tsv and reject indices outside the one-based range.
program test_settings_info
    use ricemath_machdesign
    implicit none
    type(setting_info) :: info
    character(len=4000) :: line
    character(len=:), allocatable :: fields(:), key
    integer :: unit, ios, n, p, q, i, st
    n = 0
    open (newunit=unit, file='../spec/settings.tsv', status='old', action='read')
    read (unit, '(a)') line
    do
        read (unit, '(a)', iostat=ios) line
        if (ios /= 0) exit
        if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
        allocate (character(len=len_trim(line)) :: fields(10))
        p = 1
        do i = 1, 9
            q = index(line(p:), achar(9))
            if (q == 0) error stop 'metadata column absent'
            fields(i) = line(p:p + q - 2)
            p = p + q
        end do
        fields(10) = trim(line(p:))
        n = n + 1
        call settings_info(n, info, st)
        if (st /= 0) error stop 'settings_info'
        if (info%key /= trim(fields(1))) error stop 'metadata key'
        if (trim(fields(5)) == '-' .or. trim(fields(5)) == '1') fields(5) = ''
        if (info%unit /= trim(fields(5))) error stop 'metadata unit'
        if (info%citation /= trim(fields(8))) error stop 'metadata citation'
        if (trim(fields(9)) == '-') fields(9) = ''
        if (info%locator /= trim(fields(9))) error stop 'metadata locator'
        if (info%text /= trim(fields(10))) error stop 'metadata text'
        if (info%exact .neqv. (trim(fields(4)) == '0')) error stop 'metadata exact'
        deallocate (fields)
    end do
    close (unit)
    if (n == 0 .or. settings_info_count() /= n) error stop 'metadata count'
    key = info%key
    call settings_info(0, info, st)
    if (st == 0 .or. info%key /= key) error stop 'zero index changed metadata'
    call settings_info(-1, info, st)
    if (st == 0 .or. info%key /= key) error stop 'negative index changed metadata'
    call settings_info(n + 1, info, st)
    if (st == 0 .or. info%key /= key) error stop 'past-end index changed metadata'
    print '(a,i0,a)', 'settings metadata: ', n, ' rows replayed'
end program test_settings_info
