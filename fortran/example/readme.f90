program readme
    use ricemath_machdesign
    implicit none
    real(dp) :: sigma, kb
    type(uncertain) :: result
    integer :: stat
    character(len=120) :: msg

    ! A plain call: the von Mises stress of a stress state in Pa.
    call von_mises_stress(80.0e6_dp, -20.0e6_dp, 30.0e6_dp, 25.0e6_dp, -10.0e6_dp, 15.0e6_dp, sigma)
    print '(a,es12.5,a)', 'von Mises stress: ', sigma, ' Pa'

    ! The same call with a standard deviation on each stress.
    call von_mises_stress(measured(80.0e6_dp, 1.0e6_dp), measured(-20.0e6_dp, 1.0e6_dp), &
                          measured(30.0e6_dp, 1.0e6_dp), measured(25.0e6_dp, 1.0e6_dp), &
                          measured(-10.0e6_dp, 1.0e6_dp), measured(15.0e6_dp, 1.0e6_dp), result)
    print '(a,es12.5,a,es12.5,a)', 'with uncertainty: ', result%value, ' +- ', result%std_dev, ' Pa'

    ! An error: ask for a set that does not exist, and read stat and errmsg.
    call size_factor('no_such_set', 0.02_dp, kb, stat=stat, errmsg=msg)
    print '(a,i0,a)', 'stat ', stat, ': ' // trim(msg)
end program readme
