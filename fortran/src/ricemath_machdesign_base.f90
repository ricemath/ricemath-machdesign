! Types, error handling and settings of the library. The calls are in ricemath_machdesign_calls.
module ricemath_machdesign_base
    use, intrinsic :: iso_c_binding
    use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
    use ricemath_machdesign_codes
    implicit none
    private

    integer, parameter, public :: dp = c_double

    !> A number with a standard deviation. A plain number has a standard deviation of 0.
    type, bind(c), public :: measured
        real(c_double) :: value = 0.0_c_double
        real(c_double) :: std_dev = 0.0_c_double
    end type measured

    !> A result with a standard deviation and a warning (`warning_kind` is `md_warning_*`).
    type, public :: uncertain
        real(dp) :: value = 0.0_dp
        real(dp) :: std_dev = 0.0_dp
        integer :: warning_kind = 0
        character(len=:), allocatable :: warning_input
    end type uncertain

    type, bind(c), public :: uncertain_c
        real(c_double) :: value
        real(c_double) :: std_dev
        integer(c_int32_t) :: warning_kind
        type(c_ptr) :: warning_input
        integer(c_size_t) :: warning_input_len
    end type uncertain_c

    type, bind(c), public :: detail_c
        integer(c_int32_t) :: kind
        type(c_ptr) :: argument
        integer(c_size_t) :: argument_len
        type(c_ptr) :: reason
        integer(c_size_t) :: reason_len
        integer(c_int32_t) :: line
        integer(c_int32_t) :: first
        integer(c_int32_t) :: last
    end type detail_c

    !> One fillet weld: end points in m and the leg in m.
    type, bind(c), public :: weld
        real(c_double) :: x1_m, y1_m, x2_m, y2_m, leg_m
    end type weld

    !> The settings of the library (the block belongs to the C library). Use `settings_init` first.
    type, public :: md_settings
        integer(c_int64_t), allocatable :: block(:)
    end type md_settings

    !> Metadata of one setting, with owned text in the Fortran representation.
    type, public :: setting_info
        character(len=:), allocatable :: key, unit, citation, locator, text
        logical :: exact = .false.
    end type setting_info

    type, bind(c) :: setting_info_c
        type(c_ptr) :: key
        integer(c_size_t) :: key_len
        type(c_ptr) :: unit
        integer(c_size_t) :: unit_len
        type(c_ptr) :: citation
        integer(c_size_t) :: citation_len
        type(c_ptr) :: locator
        integer(c_size_t) :: locator_len
        type(c_ptr) :: text
        integer(c_size_t) :: text_len
        integer(c_int32_t) :: exact
    end type setting_info_c

    interface
        function c_settings_size() result(n) bind(c, name='rm_machdesign_settings_size')
            import :: c_size_t
            integer(c_size_t) :: n
        end function c_settings_size
        function c_settings_default(out, detail) result(status) bind(c, name='rm_machdesign_settings_default')
            import :: c_int32_t, c_int64_t, detail_c
            integer(c_int64_t), intent(inout) :: out(*)
            type(detail_c), intent(out) :: detail
            integer(c_int32_t) :: status
        end function c_settings_default
        function c_settings_get(settings, key, key_len, out, detail) result(status) &
                bind(c, name='rm_machdesign_settings_get')
            import :: c_int32_t, c_int64_t, c_char, c_size_t, detail_c, measured
            integer(c_int64_t), intent(in) :: settings(*)
            character(kind=c_char), intent(in) :: key(*)
            integer(c_size_t), value :: key_len
            type(measured), intent(out) :: out
            type(detail_c), intent(out) :: detail
            integer(c_int32_t) :: status
        end function c_settings_get
        function c_settings_set(settings, key, key_len, value, std_dev, detail) result(status) &
                bind(c, name='rm_machdesign_settings_set')
            import :: c_int32_t, c_int64_t, c_char, c_size_t, c_double, detail_c
            integer(c_int64_t), intent(inout) :: settings(*)
            character(kind=c_char), intent(in) :: key(*)
            integer(c_size_t), value :: key_len
            real(c_double), value :: value, std_dev
            type(detail_c), intent(out) :: detail
            integer(c_int32_t) :: status
        end function c_settings_set
        function c_settings_set_fraction(settings, key, key_len, num, den, detail) result(status) &
                bind(c, name='rm_machdesign_settings_set_fraction')
            import :: c_int32_t, c_int64_t, c_char, c_size_t, detail_c
            integer(c_int64_t), intent(inout) :: settings(*)
            character(kind=c_char), intent(in) :: key(*)
            integer(c_size_t), value :: key_len
            integer(c_int64_t), value :: num, den
            type(detail_c), intent(out) :: detail
            integer(c_int32_t) :: status
        end function c_settings_set_fraction
        function c_settings_set_named(settings, key, key_len, set_key, set_key_len, detail) result(status) &
                bind(c, name='rm_machdesign_settings_set_named')
            import :: c_int32_t, c_int64_t, c_char, c_size_t, detail_c
            integer(c_int64_t), intent(inout) :: settings(*)
            character(kind=c_char), intent(in) :: key(*), set_key(*)
            integer(c_size_t), value :: key_len, set_key_len
            type(detail_c), intent(out) :: detail
            integer(c_int32_t) :: status
        end function c_settings_set_named
        function c_settings_apply_text(settings, text, text_len, applied, detail) result(status) &
                bind(c, name='rm_machdesign_settings_apply_yaml')
            import :: c_int32_t, c_int64_t, c_char, c_size_t, detail_c
            integer(c_int64_t), intent(inout) :: settings(*)
            character(kind=c_char), intent(in) :: text(*)
            integer(c_size_t), value :: text_len
            integer(c_size_t), intent(out) :: applied
            type(detail_c), intent(out) :: detail
            integer(c_int32_t) :: status
        end function c_settings_apply_text
        function c_settings_apply_env_text(settings, text, text_len, applied, detail) result(status) &
                bind(c, name='rm_machdesign_settings_apply_env_text')
            import :: c_int32_t, c_int64_t, c_char, c_size_t, detail_c
            integer(c_int64_t), intent(inout) :: settings(*)
            character(kind=c_char), intent(in) :: text(*)
            integer(c_size_t), value :: text_len
            integer(c_size_t), intent(out) :: applied
            type(detail_c), intent(out) :: detail
            integer(c_int32_t) :: status
        end function c_settings_apply_env_text
        function c_settings_apply_env_var(settings, name, name_len, val, val_len, used, detail) result(status) &
                bind(c, name='rm_machdesign_settings_apply_env_var')
            import :: c_int32_t, c_int64_t, c_char, c_size_t, detail_c
            integer(c_int64_t), intent(inout) :: settings(*)
            character(kind=c_char), intent(in) :: name(*), val(*)
            integer(c_size_t), value :: name_len, val_len
            integer(c_int32_t), intent(out) :: used
            type(detail_c), intent(out) :: detail
            integer(c_int32_t) :: status
        end function c_settings_apply_env_var
        function c_settings_yaml(settings, buffer, capacity, needed, detail) result(status) &
                bind(c, name='rm_machdesign_settings_yaml')
            import :: c_int32_t, c_int64_t, c_char, c_size_t, detail_c
            integer(c_int64_t), intent(in) :: settings(*)
            character(kind=c_char), intent(out) :: buffer(*)
            integer(c_size_t), value :: capacity
            integer(c_size_t), intent(out) :: needed
            type(detail_c), intent(out) :: detail
            integer(c_int32_t) :: status
        end function c_settings_yaml
        function c_settings_fingerprint(settings, out, detail) result(status) &
                bind(c, name='rm_machdesign_settings_fingerprint')
            import :: c_int32_t, c_int64_t, detail_c
            integer(c_int64_t), intent(in) :: settings(*)
            integer(c_int64_t), intent(out) :: out
            type(detail_c), intent(out) :: detail
            integer(c_int32_t) :: status
        end function c_settings_fingerprint
        function c_settings_validate(settings, detail) result(status) bind(c, name='rm_machdesign_settings_validate')
            import :: c_int32_t, c_int64_t, detail_c
            integer(c_int64_t), intent(in) :: settings(*)
            type(detail_c), intent(out) :: detail
            integer(c_int32_t) :: status
        end function c_settings_validate
        function c_settings_info_count() result(n) bind(c, name='rm_machdesign_settings_info_count')
            import :: c_size_t
            integer(c_size_t) :: n
        end function c_settings_info_count
        function c_settings_info(index, out, detail) result(status) bind(c, name='rm_machdesign_settings_info')
            import :: c_size_t, c_int32_t, setting_info_c, detail_c
            integer(c_size_t), value :: index
            type(setting_info_c), intent(out) :: out
            type(detail_c), intent(out) :: detail
            integer(c_int32_t) :: status
        end function c_settings_info
    end interface

    public :: finish, fail, given, from_c, error_message
    public :: settings_init, settings_get, settings_set, settings_set_fraction, settings_set_named
    public :: settings_apply_yaml, settings_apply_env_text, settings_from_file, settings_from_env
    public :: settings_to_yaml, settings_describe, settings_fingerprint, settings_validate
    public :: settings_set_default, settings_default_get, settings_env_prefix
    public :: settings_info, settings_info_count

    character(len=*), parameter :: settings_env_prefix = 'RICEMATH_MACHDESIGN_'
    type(md_settings), save :: program_default

contains

    function text_of(p, n) result(s)
        type(c_ptr), intent(in) :: p
        integer(c_size_t), intent(in) :: n
        character(len=:), allocatable :: s
        character(kind=c_char), pointer :: chars(:)
        integer :: i
        if (.not. c_associated(p) .or. n == 0_c_size_t) then
            s = ''
            return
        end if
        call c_f_pointer(p, chars, [int(n)])
        allocate (character(len=int(n)) :: s)
        do i = 1, int(n)
            s(i:i) = chars(i)
        end do
    end function text_of

    !> The text of an error: its kind, the argument, the reason and, for a config text, the line.
    function error_message(status, detail) result(msg)
        integer(c_int32_t), intent(in) :: status
        type(detail_c), intent(in) :: detail
        character(len=:), allocatable :: msg
        character(len=16) :: line
        msg = error_name(status)
        if (detail%argument_len > 0_c_size_t) msg = msg // ': ' // text_of(detail%argument, detail%argument_len)
        if (detail%reason_len > 0_c_size_t) msg = msg // ': ' // text_of(detail%reason, detail%reason_len)
        if (detail%line > 0) then
            write (line, '(i0)') detail%line
            msg = msg // ' (line ' // trim(line) // ')'
        end if
    end function error_message

    !> Report the status of a call: set `stat` and `errmsg`; with no `stat` an error stops the program.
    subroutine finish(status, detail, stat, errmsg)
        integer(c_int32_t), intent(in) :: status
        type(detail_c), intent(in) :: detail
        integer, intent(out), optional :: stat
        character(len=*), intent(out), optional :: errmsg
        if (present(errmsg)) errmsg = ''
        if (present(stat)) stat = int(status)
        if (status == 0_c_int32_t) return
        if (present(stat)) then
            if (present(errmsg)) errmsg = error_message(status, detail)
        else
            error stop 'ricemath_machdesign: ' // error_message(status, detail)
        end if
    end subroutine finish

    !> Report an error of the Fortran layer (no C call was made).
    subroutine fail(status, reason, stat, errmsg)
        integer(c_int32_t), intent(in) :: status
        character(len=*), intent(in) :: reason
        integer, intent(out), optional :: stat
        character(len=*), intent(out), optional :: errmsg
        if (present(errmsg)) errmsg = ''
        if (present(stat)) stat = int(status)
        if (present(stat)) then
            if (present(errmsg)) errmsg = error_name(status) // ': ' // reason
        else
            error stop 'ricemath_machdesign: ' // error_name(status) // ': ' // reason
        end if
    end subroutine fail

    pure function given(settings) result(yes)
        type(md_settings), intent(in), optional :: settings
        logical :: yes
        yes = .false.
        if (present(settings)) yes = allocated(settings%block)
    end function given

    subroutine from_c(res, out)
        type(uncertain_c), intent(in) :: res
        type(uncertain), intent(out) :: out
        out%value = res%value
        out%std_dev = res%std_dev
        out%warning_kind = int(res%warning_kind)
        out%warning_input = text_of(res%warning_input, res%warning_input_len)
    end subroutine from_c

    !> Write the default settings into `s`.
    subroutine settings_init(s, stat, errmsg)
        type(md_settings), intent(out) :: s
        integer, intent(out), optional :: stat
        character(len=*), intent(out), optional :: errmsg
        type(detail_c) :: detail
        integer(c_int32_t) :: status
        allocate (s%block((int(c_settings_size()) + 7) / 8))
        s%block = 0_c_int64_t
        status = c_settings_default(s%block, detail)
        call finish(status, detail, stat, errmsg)
    end subroutine settings_init

    subroutine settings_get(s, key, value, std_dev, stat, errmsg)
        type(md_settings), intent(in) :: s
        character(len=*), intent(in) :: key
        real(dp), intent(out) :: value, std_dev
        integer, intent(out), optional :: stat
        character(len=*), intent(out), optional :: errmsg
        type(detail_c) :: detail
        type(measured) :: m
        integer(c_int32_t) :: status
        value = ieee_value(1.0_dp, ieee_quiet_nan)
        std_dev = value
        status = c_settings_get(s%block, key, int(len(key), c_size_t), m, detail)
        if (status == 0_c_int32_t) then
            value = m%value
            std_dev = m%std_dev
        end if
        call finish(status, detail, stat, errmsg)
    end subroutine settings_get

    !> Set a value and its standard deviation (a key that ends in `_sd` sets the standard deviation).
    subroutine settings_set(s, key, value, std_dev, stat, errmsg)
        type(md_settings), intent(inout) :: s
        character(len=*), intent(in) :: key
        real(dp), intent(in) :: value
        real(dp), intent(in), optional :: std_dev
        integer, intent(out), optional :: stat
        character(len=*), intent(out), optional :: errmsg
        type(detail_c) :: detail
        integer(c_int32_t) :: status
        real(dp) :: sd
        sd = 0.0_dp
        if (present(std_dev)) sd = std_dev
        status = c_settings_set(s%block, key, int(len(key), c_size_t), value, sd, detail)
        call finish(status, detail, stat, errmsg)
    end subroutine settings_set

    subroutine settings_set_fraction(s, key, num, den, stat, errmsg)
        type(md_settings), intent(inout) :: s
        character(len=*), intent(in) :: key
        integer(c_int64_t), intent(in) :: num, den
        integer, intent(out), optional :: stat
        character(len=*), intent(out), optional :: errmsg
        type(detail_c) :: detail
        integer(c_int32_t) :: status
        status = c_settings_set_fraction(s%block, key, int(len(key), c_size_t), num, den, detail)
        call finish(status, detail, stat, errmsg)
    end subroutine settings_set_fraction

    !> Select a named set (a calibration or a table of constants) for a set field.
    subroutine settings_set_named(s, key, set_key, stat, errmsg)
        type(md_settings), intent(inout) :: s
        character(len=*), intent(in) :: key, set_key
        integer, intent(out), optional :: stat
        character(len=*), intent(out), optional :: errmsg
        type(detail_c) :: detail
        integer(c_int32_t) :: status
        status = c_settings_set_named(s%block, key, int(len(key), c_size_t), set_key, int(len(set_key), c_size_t), detail)
        call finish(status, detail, stat, errmsg)
    end subroutine settings_set_named

    !> Apply the section `machdesign` of a `.yml` text; `applied` is the number of lines applied.
    subroutine settings_apply_yaml(s, text, applied, stat, errmsg)
        type(md_settings), intent(inout) :: s
        character(len=*), intent(in) :: text
        integer, intent(out), optional :: applied
        integer, intent(out), optional :: stat
        character(len=*), intent(out), optional :: errmsg
        type(detail_c) :: detail
        integer(c_size_t) :: n
        integer(c_int32_t) :: status
        status = c_settings_apply_text(s%block, text, int(len(text), c_size_t), n, detail)
        if (present(applied)) applied = int(n)
        call finish(status, detail, stat, errmsg)
    end subroutine settings_apply_yaml

    !> Apply the text of a `.env` file; `applied` is the number of lines applied.
    subroutine settings_apply_env_text(s, text, applied, stat, errmsg)
        type(md_settings), intent(inout) :: s
        character(len=*), intent(in) :: text
        integer, intent(out), optional :: applied
        integer, intent(out), optional :: stat
        character(len=*), intent(out), optional :: errmsg
        type(detail_c) :: detail
        integer(c_size_t) :: n
        integer(c_int32_t) :: status
        status = c_settings_apply_env_text(s%block, text, int(len(text), c_size_t), n, detail)
        if (present(applied)) applied = int(n)
        call finish(status, detail, stat, errmsg)
    end subroutine settings_apply_env_text

    subroutine read_file(path, text, stat, errmsg)
        character(len=*), intent(in) :: path
        character(len=:), allocatable, intent(out) :: text
        integer, intent(out), optional :: stat
        character(len=*), intent(out), optional :: errmsg
        integer :: unit, ios, n
        open (newunit=unit, file=path, access='stream', form='unformatted', status='old', action='read', iostat=ios)
        if (ios /= 0) then
            text = ''
            call fail(md_bad_argument, 'cannot open the file ' // path, stat, errmsg)
            return
        end if
        inquire (unit=unit, size=n)
        allocate (character(len=n) :: text)
        read (unit, iostat=ios) text
        close (unit)
        if (ios /= 0) then
            text = ''
            call fail(md_bad_argument, 'cannot read the file ' // path, stat, errmsg)
            return
        end if
        if (present(stat)) stat = 0
        if (present(errmsg)) errmsg = ''
    end subroutine read_file

    !> Defaults (or the settings already in `s` when `keep` is true), then the section `machdesign` of a file.
    subroutine settings_from_file(s, path, keep, stat, errmsg)
        type(md_settings), intent(inout) :: s
        character(len=*), intent(in) :: path
        logical, intent(in), optional :: keep
        integer, intent(out), optional :: stat
        character(len=*), intent(out), optional :: errmsg
        character(len=:), allocatable :: text
        integer :: st
        character(len=256) :: msg
        logical :: k
        k = .false.
        if (present(keep)) k = keep
        if (.not. (k .and. allocated(s%block))) call settings_init(s)
        call read_file(path, text, st, msg)
        if (st /= 0) then
            call fail(int(st, c_int32_t), trim(msg), stat, errmsg)
            return
        end if
        call settings_apply_yaml(s, text, stat=stat, errmsg=errmsg)
    end subroutine settings_from_file

    !> Defaults (or the settings already in `s` when `keep` is true), then the variables `RICEMATH_MACHDESIGN_*`.
    subroutine settings_from_env(s, applied, keep, stat, errmsg)
        type(md_settings), intent(inout) :: s
        integer, intent(out), optional :: applied
        logical, intent(in), optional :: keep
        integer, intent(out), optional :: stat
        character(len=*), intent(out), optional :: errmsg
        character(len=:), allocatable :: text, line, head, key, name
        character(len=:), allocatable :: val
        integer :: p, q, n, nlen, vlen, st, count, i
        integer(c_size_t) :: dummy
        integer(c_int32_t) :: used, status
        type(detail_c) :: detail
        logical :: k
        k = .false.
        if (present(keep)) k = keep
        count = 0
        if (.not. (k .and. allocated(s%block))) call settings_init(s)
        call settings_to_yaml(s, text)
        head = ''
        p = 1
        do while (p <= len(text))
            q = index(text(p:), new_line('a'))
            if (q == 0) then
                line = text(p:)
                p = len(text) + 1
            else
                line = text(p:p + q - 2)
                p = p + q
            end if
            i = index(line, '#')
            if (i > 0) line = line(:i - 1)
            n = index(line, ':')
            if (n == 0) cycle
            key = trim(adjustl(line(:n - 1)))
            if (key == 'machdesign' .or. key == 'set') cycle
            if (line(1:4) /= '    ') then
                head = key
                if (len_trim(line(n + 1:)) > 0 .or. .true.) call try_name(key)
            else
                call try_name(head // '__' // key)
            end if
        end do
        if (present(applied)) applied = count
        if (present(stat)) stat = 0
        if (present(errmsg)) errmsg = ''
    contains
        subroutine try_name(suffix)
            character(len=*), intent(in) :: suffix
            integer :: j
            name = settings_env_prefix // suffix
            do j = 1, len(name)
                if (name(j:j) >= 'a' .and. name(j:j) <= 'z') name(j:j) = achar(iachar(name(j:j)) - 32)
            end do
            call get_environment_variable(name, length=nlen, status=st)
            if (st /= 0) return
            allocate (character(len=nlen) :: val)
            call get_environment_variable(name, value=val, status=st)
            if (st == 0) then
                status = c_settings_apply_env_var(s%block, name, int(len(name), c_size_t), val, &
                                                  int(nlen, c_size_t), used, detail)
                vlen = nlen
                dummy = 0_c_size_t
                if (status /= 0_c_int32_t) then
                    call finish(status, detail, stat, errmsg)
                    return
                end if
                if (used == 1_c_int32_t) count = count + 1
            end if
            deallocate (val)
        end subroutine try_name
    end subroutine settings_from_env

    !> The settings as config text (the section `machdesign`).
    subroutine settings_to_yaml(s, text, stat, errmsg)
        type(md_settings), intent(in) :: s
        character(len=:), allocatable, intent(out) :: text
        integer, intent(out), optional :: stat
        character(len=*), intent(out), optional :: errmsg
        type(detail_c) :: detail
        integer(c_size_t) :: needed, written
        integer(c_int32_t) :: status
        character(kind=c_char) :: probe(1)
        status = c_settings_yaml(s%block, probe, 0_c_size_t, needed, detail)
        allocate (character(len=int(needed)) :: text)
        status = c_settings_yaml(s%block, text, needed, written, detail)
        call finish(status, detail, stat, errmsg)
    end subroutine settings_to_yaml

    !> Say which numbers are in use: for each key the value and standard deviation, with the source of the comment.
    subroutine settings_describe(s, text)
        type(md_settings), intent(in) :: s
        character(len=:), allocatable, intent(out) :: text
        character(len=:), allocatable :: yaml, line, head, key, note
        character(len=200) :: row
        real(dp) :: v, sd
        integer :: p, q, n, i, st
        call settings_to_yaml(s, yaml)
        text = ''
        head = ''
        p = 1
        do while (p <= len(yaml))
            q = index(yaml(p:), new_line('a'))
            if (q == 0) then
                line = yaml(p:)
                p = len(yaml) + 1
            else
                line = yaml(p:p + q - 2)
                p = p + q
            end if
            note = ''
            i = index(line, '#')
            if (i > 0) then
                note = trim(adjustl(line(i + 1:)))
                line = line(:i - 1)
            end if
            n = index(line, ':')
            if (n == 0) cycle
            key = trim(adjustl(line(:n - 1)))
            if (key == 'machdesign' .or. key == 'set') cycle
            if (len_trim(line(n + 1:)) == 0) then
                head = key
                cycle
            end if
            if (line(1:4) == '    ') key = head // '.' // key
            if (len(key) > 3) then
                if (key(len(key) - 2:) == '_sd') cycle
            end if
            call settings_get(s, key, v, sd, stat=st)
            if (st /= 0) cycle
            write (row, '(a,a,es23.15e3,a,es23.15e3)') key, ' = ', v, ' +- ', sd
            text = text // trim(row) // new_line('a') // '    source: ' // note // new_line('a')
        end do
    end subroutine settings_describe

    !> Number of metadata entries; settings_info uses indices from 1 through this count.
    function settings_info_count() result(n)
        integer :: n
        n = int(c_settings_info_count())
    end function settings_info_count

    !> settings_info(index, info): read metadata at a one-based index; preserve info on an error.
    subroutine settings_info(index, info, stat, errmsg)
        integer, intent(in) :: index
        type(setting_info), intent(inout) :: info
        integer, intent(out), optional :: stat
        character(len=*), intent(out), optional :: errmsg
        type(setting_info_c) :: raw
        type(detail_c) :: detail
        integer(c_int32_t) :: status
        status = c_settings_info(int(index, c_size_t) - 1_c_size_t, raw, detail)
        if (status == 0_c_int32_t) then
            info%key = text_of(raw%key, raw%key_len)
            info%unit = text_of(raw%unit, raw%unit_len)
            info%citation = text_of(raw%citation, raw%citation_len)
            info%locator = text_of(raw%locator, raw%locator_len)
            info%text = text_of(raw%text, raw%text_len)
            info%exact = raw%exact /= 0_c_int32_t
        end if
        call finish(status, detail, stat, errmsg)
    end subroutine settings_info

    function settings_fingerprint(s) result(fp)
        type(md_settings), intent(in) :: s
        integer(c_int64_t) :: fp
        type(detail_c) :: detail
        integer(c_int32_t) :: status
        status = c_settings_fingerprint(s%block, fp, detail)
    end function settings_fingerprint

    subroutine settings_validate(s, stat, errmsg)
        type(md_settings), intent(in) :: s
        integer, intent(out), optional :: stat
        character(len=*), intent(out), optional :: errmsg
        type(detail_c) :: detail
        integer(c_int32_t) :: status
        status = c_settings_validate(s%block, detail)
        call finish(status, detail, stat, errmsg)
    end subroutine settings_validate

    !> Keep a copy of `s` as the settings of the program (`settings_default_get` gives it back).
    subroutine settings_set_default(s)
        type(md_settings), intent(in) :: s
        program_default = s
    end subroutine settings_set_default

    !> The settings of the program: the defaults until `settings_set_default` is called.
    subroutine settings_default_get(s)
        type(md_settings), intent(out) :: s
        if (allocated(program_default%block)) then
            s = program_default
        else
            call settings_init(s)
        end if
    end subroutine settings_default_get

end module ricemath_machdesign_base
