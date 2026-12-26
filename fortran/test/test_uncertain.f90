! Uncertain numbers: the generic form with `measured`, the correlation and the gradient (spec/uncertainty.md).
program test_uncertain
    use ricemath_machdesign
    implicit none
    type(measured) :: sxx, syy, szz, sxy, syz, szx
    type(uncertain) :: res
    real(dp) :: plain, grad(6), eye(6, 6), corr(6, 6), values(6), sds(6), expect
    integer :: st, i
    character(len=200) :: msg
    values = [80.0e6_dp, -20.0e6_dp, 30.0e6_dp, 25.0e6_dp, -10.0e6_dp, 15.0e6_dp]
    sds = [1.0e6_dp, 2.0e6_dp, 0.5e6_dp, 1.0e6_dp, 0.0_dp, 0.3e6_dp]
    sxx = measured(values(1), sds(1))
    syy = measured(values(2), sds(2))
    szz = measured(values(3), sds(3))
    sxy = measured(values(4), sds(4))
    syz = measured(values(5), sds(5))
    szx = measured(values(6), sds(6))
    call von_mises_stress(values(1), values(2), values(3), values(4), values(5), values(6), plain, stat=st)
    if (st /= 0) error stop 'plain call'
    ! the value of the form with measured numbers is the plain value
    call von_mises_stress(sxx, syy, szz, sxy, syz, szx, res, stat=st, errmsg=msg)
    if (st /= 0) error stop 'measured call: ' // trim(msg)
    if (abs(res%value - plain) > 0.0_dp) error stop 'value of the measured form'
    ! independent inputs: the standard deviation is the root of the sum of (gradient * sd)^2
    call von_mises_stress_propagate(values, sds, res, grad, stat=st)
    if (st /= 0) error stop 'propagate'
    expect = sqrt(sum((grad * sds)**2))
    if (abs(res%std_dev - expect) > 1.0e-9_dp * expect) error stop 'standard deviation without correlation'
    ! the unit matrix is the same as no matrix
    eye = 0.0_dp
    do i = 1, 6
        eye(i, i) = 1.0_dp
    end do
    call von_mises_stress_propagate(values, sds, res, grad, correlation=eye, stat=st)
    if (st /= 0 .or. abs(res%std_dev - expect) > 1.0e-9_dp * expect) error stop 'unit correlation'
    ! a correlation that is not a correlation matrix is refused
    corr = eye
    corr(1, 2) = 2.0_dp
    corr(2, 1) = 2.0_dp
    call von_mises_stress_propagate(values, sds, res, grad, correlation=corr, stat=st, errmsg=msg)
    if (st == 0) error stop 'a bad correlation gives an error'
    ! a negative standard deviation is refused
    call von_mises_stress(measured(1.0_dp, -1.0_dp), syy, szz, sxy, syz, szx, res, stat=st, errmsg=msg)
    if (st == 0) error stop 'a negative standard deviation gives an error'
    ! a list of the wrong length is refused by the Fortran layer
    call von_mises_stress_propagate(values(1:5), sds(1:5), res, grad, stat=st, errmsg=msg)
    if (st == 0) error stop 'a short list gives an error'
    print '(a)', 'uncertain numbers ok'
end program test_uncertain
