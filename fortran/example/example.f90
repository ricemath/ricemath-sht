program example
  use ricemath_sht
  implicit none
  real(sht_dp) :: cosines(3), weights(3)
  integer :: status
  call sht_gauss_legendre_rings(cosines, weights, status)
  if (status /= SHT_OK) then
    print "(a)", sht_status_text(status)
    stop 1
  end if
  print "(2f20.16)", cosines(1), weights(1)
  call sht_gauss_legendre_rings(cosines, weights(1:2), status)
  print "(i0,1x,a)", status, sht_status_text(status)
end program example
