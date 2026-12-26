! One invalid call for each function (the calls are in generated_cases.f90).
program test_invalid
    use generated_cases, only: run_invalid
    implicit none
    integer :: count, failed
    call run_invalid(count, failed)
    if (count == 0) error stop 'no function was tested'
    if (failed /= 0) error stop 'a call with an invalid input gave no error'
    print '(a,i0,a)', 'invalid inputs: ', count, ' calls refused'
end program test_invalid
