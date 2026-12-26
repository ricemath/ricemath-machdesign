! Settings: replay of spec/config_cases.tsv, a file, the environment, the default, YAML text and describe.
program test_settings
    use ricemath_machdesign
    implicit none
    character(len=*), parameter :: tab = achar(9)
    integer :: unit, ios, cases, failed
    character(len=4000) :: line
    cases = 0
    failed = 0
    open (newunit=unit, file='../spec/config_cases.tsv', status='old', action='read', iostat=ios)
    if (ios /= 0) error stop 'cannot read spec/config_cases.tsv'
    do
        read (unit, '(a)', iostat=ios) line
        if (ios /= 0) exit
        if (len_trim(line) == 0 .or. line(1:1) == '#' .or. line(1:3) == 'id' // tab) cycle
        call one_case(trim(line))
    end do
    close (unit)
    print '(a,i0,a,i0,a)', 'config cases: ', cases, ' replayed, ', failed, ' failed'
    if (cases == 0) error stop 'no config case found'
    if (failed /= 0) error stop 'a settings case failed'
    call other_calls()

contains

    function unescape(text) result(out)
        character(len=*), intent(in) :: text
        character(len=:), allocatable :: out
        integer :: i
        out = ''
        i = 1
        do while (i <= len(text))
            if (text(i:i) == '\' .and. i < len(text)) then
                select case (text(i + 1:i + 1))
                case ('n')
                    out = out // new_line('a')
                case ('r')
                    out = out // achar(13)
                case ('t')
                    out = out // tab
                case default
                    out = out // text(i:i + 1)
                end select
                i = i + 2
            else
                out = out // text(i:i)
                i = i + 1
            end if
        end do
    end function unescape

    subroutine split(row, fields, n)
        character(len=*), intent(in) :: row
        character(len=:), allocatable, intent(out) :: fields(:)
        integer, intent(out) :: n
        integer :: p, q
        allocate (character(len=len(row)) :: fields(5))
        fields = ''
        n = 0
        p = 1
        do
            n = n + 1
            q = index(row(p:), tab)
            if (q == 0) then
                fields(n) = row(p:)
                exit
            end if
            fields(n) = row(p:p + q - 2)
            p = p + q
            if (n == 5) exit
        end do
    end subroutine split

    function itoa(i) result(t)
        integer, intent(in) :: i
        character(len=:), allocatable :: t
        character(len=16) :: b
        write (b, '(i0)') i
        t = trim(b)
    end function itoa

    subroutine one_case(row)
        character(len=*), intent(in) :: row
        character(len=:), allocatable :: fields(:), text
        type(md_settings) :: s
        integer :: n, st, applied, want, line_no, p, q, i
        character(len=300) :: msg
        character(len=:), allocatable :: expect, kind, check
        call split(row, fields, n)
        if (n < 4) return
        cases = cases + 1
        text = unescape(trim(fields(3)))
        expect = trim(fields(4))
        call settings_init(s)
        if (trim(fields(2)) == 'yaml') then
            call settings_apply_yaml(s, text, applied, st, msg)
        else
            call settings_apply_env_text(s, text, applied, st, msg)
        end if
        if (expect(1:2) == 'ok') then
            read (expect(4:), *, iostat=i) want
            if (st /= 0 .or. applied /= want) call bad(trim(fields(1)), 'result ' // trim(msg))
        else
            p = index(expect(7:), ' ')
            kind = expect(7:7 + p - 2)
            read (expect(7 + p:), *, iostat=i) line_no
            if (error_name(int(st, kind=4)) /= 'Config' // kind) call bad(trim(fields(1)), 'kind ' // trim(msg))
            if (index(msg, '(line ' // itoa(line_no) // ')') == 0) call bad(trim(fields(1)), 'line ' // trim(msg))
        end if
        check = trim(fields(5))
        do while (len(check) > 0)
            q = index(check, ';')
            if (q == 0) q = len(check) + 1
            call check_one(trim(fields(1)), s, check(:q - 1))
            check = check(min(q + 1, len(check) + 1):)
        end do
    end subroutine one_case


    subroutine bad(id, what)
        character(len=*), intent(in) :: id, what
        failed = failed + 1
        print '(a)', 'config case ' // id // ': ' // what
    end subroutine bad

    subroutine check_one(id, sett, item)
        character(len=*), intent(in) :: id, item
        type(md_settings), intent(in) :: sett
        integer :: e, sp, st
        real(dp) :: v, sd, wv, wsd
        e = index(item, '=')
        sp = e + index(item(e + 1:), ' ')
        read (item(e + 1:sp - 1), *) wv
        read (item(sp + 1:), *) wsd
        call settings_get(sett, item(:e - 1), v, sd, stat=st)
        if (st /= 0 .or. abs(v - wv) > 0.0_dp .or. abs(sd - wsd) > 0.0_dp) call bad(id, 'value of ' // item(:e - 1))
    end subroutine check_one

    subroutine other_calls()
        type(md_settings) :: s, t, u
        character(len=:), allocatable :: yaml, text
        character(len=300) :: msg
        character(len=64) :: envval
        integer :: st, applied, unit, n
        real(dp) :: v, sd, c1, c2
        ! the defaults, set the default, and the settings of the program
        call settings_init(s)
        call settings_set(s, 'constants.speed_of_light', 3.0e8_dp, stat=st)
        if (st /= 0) error stop 'settings_set'
        call settings_set_default(s)
        call settings_default_get(t)
        call settings_get(t, 'constants.speed_of_light', v, sd)
        if (abs(v - 3.0e8_dp) > 0.0_dp) error stop 'set the default'
        ! write as YAML and read it back
        call settings_to_yaml(s, yaml)
        if (index(yaml, 'machdesign') == 0) error stop 'yaml text'
        call settings_init(u)
        call settings_apply_yaml(u, yaml, applied, st, msg)
        if (st /= 0) error stop 'yaml round trip: ' // trim(msg)
        if (settings_fingerprint(u) /= settings_fingerprint(s)) error stop 'fingerprint after the round trip'
        call settings_validate(s, st)
        if (st /= 0) error stop 'validate'
        ! a file
        open (newunit=unit, file='build/settings_test.yml', status='replace', action='write')
        write (unit, '(a)') 'machdesign:'
        write (unit, '(a)') '  constants.speed_of_light: 2.9e8'
        close (unit)
        call settings_from_file(t, 'build/settings_test.yml', stat=st, errmsg=msg)
        if (st /= 0) error stop 'from file: ' // trim(msg)
        call settings_get(t, 'constants.speed_of_light', v, sd)
        if (abs(v - 2.9e8_dp) > 0.0_dp) error stop 'value from the file'
        call settings_from_file(t, 'build/no_such_file.yml', stat=st, errmsg=msg)
        if (st == 0) error stop 'a missing file gives an error'
        ! the environment
        call get_environment_variable('RICEMATH_MACHDESIGN_CONSTANTS__SPEED_OF_LIGHT', envval, status=n)
        call settings_from_env(t, applied, stat=st, errmsg=msg)
        if (st /= 0) error stop 'from env: ' // trim(msg)
        call settings_get(t, 'constants.speed_of_light', c1, c2)
        if (n == 0) then
            read (envval, *) v
            if (applied < 1 .or. abs(c1 - v) > 0.0_dp) error stop 'value from the environment'
        else
            if (applied /= 0) error stop 'no variable is set'
        end if
        ! describe
        call settings_describe(t, text)
        if (index(text, 'constants.speed_of_light') == 0) error stop 'describe'
        ! a bad key
        call settings_get(t, 'no.such.key', v, sd, stat=st, errmsg=msg)
        if (st == 0) error stop 'a bad key gives an error'
        print '(a)', 'settings: file, environment, default, yaml and describe ok'
    end subroutine other_calls

end program test_settings
