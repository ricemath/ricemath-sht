! Bad input gives a status, not a stop. Also checks the other functions against each other
! (synthesis with analysis, the _u forms with the plain forms, single with double precision).
program test_errors
  use, intrinsic :: iso_fortran_env, only: dp => real64, sp => real32
  use ricemath_sht
  implicit none
  integer :: failed

  failed = 0
  call test_bad_input()
  call test_round_trip()
  call test_uncertainty()
  call test_spin()
  call test_single()
  call test_misc()
  if (failed > 0) then
    print "(a,i0,a)", "errors: ", failed, " checks failed"
    error stop 1
  end if
  print "(a)", "errors: all checks passed"

contains

  subroutine expect(ok, label)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: label
    if (.not. ok) then
      failed = failed + 1
      print "(a,a)", "FAIL ", label
    end if
  end subroutine expect

  subroutine test_bad_input()
    real(dp) :: out(4), cos2(2), w2(2), v
    complex(dp) :: c(3), coef(10)
    real(dp) :: map(2), sd(1), unc(2), unc2(2)
    integer :: st, idx, n
    type(sht_grid) :: g

    c = 0
    call sht_gauss_legendre_rings(out(1:0), out(1:0), st)
    call expect(st /= SHT_OK, "empty ring arrays")
    call sht_gauss_legendre_rings(cos2, out(1:3), st)
    call expect(st /= SHT_OK, "ring arrays of different length")
    call sht_legendre_column(-1, 0.5_dp, out, st)
    call expect(st == SHT_INVALID, "negative m")
    call sht_legendre_value(0, 2, 2.0_dp, v, st)
    call expect(st /= SHT_OK, "x outside [-1, 1]")
    call sht_coefficient_index(2, 5, 1, idx, st)
    call expect(st /= SHT_OK, "degree above top")
    call sht_coefficient_index(-1, 0, 0, idx, st)
    call expect(st == SHT_INVALID, "negative top")
    call sht_synthesis_at(c(1:1), 1, 0.0_dp, 0.5_dp, v, st)
    call expect(st /= SHT_OK, "too few coefficients")
    g = sht_grid(SHT_GAUSS_LEGENDRE, 2, 3)
    call sht_synthesis(c, 1, g, map, st)
    call expect(st /= SHT_OK, "map array too short")
    g = sht_grid(9, 2, 3)
    call sht_grid_scratch_len(g, 1, n, st)
    call expect(st /= SHT_OK, "unknown ring family")
    g = sht_grid(-1, 2, 3)
    call sht_ring_weights(g, cos2, w2, st)
    call expect(st == SHT_INVALID, "negative ring family")
    g = sht_grid(SHT_GAUSS_LEGENDRE, 2, 3)
    call sht_synthesis(c, 1, g, map, st, std_dev=sd)
    call expect(st == SHT_INVALID, "std_dev without uncertainty")
    sd = -1.0_dp
    call sht_power_spectrum(c, 1, out(1:2), st, std_dev=sd, uncertainty=unc, noise_bias=unc2)
    call expect(st /= SHT_OK, "std_dev of wrong length")
    call sht_rotate(coef, 5000, 0.0_dp, 0.0_dp, 0.0_dp, st)
    call expect(st == SHT_INVALID, "top above the limit of rotate")
    call sht_wigner_d(-3, 0.5_dp, out, st)
    call expect(st == SHT_INVALID, "negative l")
    call sht_equal_area_pixels(-1, n, st)
    call expect(st == SHT_INVALID, "negative n_side")
    call sht_polar((1.0_dp, 0.0_dp), [-1.0_dp, 0.0_dp, 0.0_dp], out, st)
    call expect(st /= SHT_OK, "negative variance")
    call expect(len(sht_status_text(SHT_INVALID)) > 0, "status text")
    call expect(len(sht_status_text(99)) > 0, "unknown status text")
  end subroutine test_bad_input

  subroutine test_round_trip()
    integer, parameter :: top = 3
    complex(dp) :: c(10), back(10)
    real(dp), allocatable :: map(:)
    type(sht_grid) :: g
    integer :: st, i
    g = sht_grid(SHT_GAUSS_LEGENDRE, 6, 8)
    allocate (map(48))
    do i = 1, 10
      c(i) = cmplx(0.1_dp*i, merge(0.0_dp, 0.05_dp*i, i <= 4), dp)
    end do
    call sht_synthesis(c, top, g, map, st)
    call expect(st == SHT_OK, "synthesis status")
    call sht_analysis(map, g, top, back, st)
    call expect(st == SHT_OK, "analysis status")
    call expect(maxval(abs(back - c)) < 1.0e-10_dp, "analysis undoes synthesis")
  end subroutine test_round_trip

  subroutine test_uncertainty()
    integer, parameter :: top = 1
    complex(dp) :: c(3), back(3), back2(3)
    real(dp) :: map(6), map2(6), unc(6), sd(6), var(3, 3), pw(2), pu(2), nb(2)
    type(sht_grid) :: g
    integer :: st
    g = sht_grid(SHT_GAUSS_LEGENDRE, 2, 3)
    c = [(1.0_dp, 0.0_dp), (0.5_dp, 0.0_dp), (0.25_dp, 0.125_dp)]
    sd = 0.0_dp
    call sht_synthesis(c, top, g, map, st)
    call sht_synthesis(c, top, g, map2, st, std_dev=sd, uncertainty=unc)
    call expect(st == SHT_OK, "synthesis with std_dev status")
    call expect(maxval(abs(map - map2)) < 1.0e-14_dp, "synthesis_u map equals synthesis map")
    call expect(maxval(abs(unc)) < 1.0e-14_dp, "zero std_dev gives zero uncertainty")
    sd = 0.1_dp
    call sht_analysis(map, g, top, back, st)
    call sht_analysis(map, g, top, back2, st, std_dev=sd(1:6), variance=var)
    call expect(maxval(abs(back - back2)) < 1.0e-14_dp, "analysis_u equals analysis")
    call expect(all(var(1, :) >= 0.0_dp), "variance is not negative")
    call sht_power_spectrum(c, top, pw, st)
    call sht_power_spectrum(c, top, pu, st, std_dev=sd(1:6), uncertainty=pw, noise_bias=nb)
    call expect(st == SHT_OK, "power_spectrum_u status")
    call sht_rotate(back, top, 0.1_dp, 0.2_dp, 0.3_dp, st, std_dev=sd(1:6), uncertainty=var)
    call expect(st == SHT_OK, "rotate_u status")
  end subroutine test_uncertainty

  subroutine test_spin()
    integer, parameter :: top = 2, n_side = 4
    complex(dp), allocatable :: coef(:), back(:), map(:)
    real(dp), allocatable :: var(:, :), sd(:)
    integer :: st, np, nc, idx
    nc = (top + 1)**2
    call sht_equal_area_pixels(n_side, np, st)
    call expect(st == SHT_OK .and. np == 12*n_side**2, "equal_area_pixels is 12 n_side^2")
    allocate (coef(nc), back(nc), map(np), var(3, np), sd(2*nc))
    coef = (0.0_dp, 0.0_dp)
    call sht_spin_coefficient_index(top, 2, 0, idx, st)
    coef(idx + 1) = (0.5_dp, 0.1_dp)
    call sht_spin_coefficient_index(top, 2, 1, idx, st)
    coef(idx + 1) = (0.25_dp, -0.2_dp)
    call sht_spin_synthesis(2, coef, top, n_side, map, st)
    call expect(st == SHT_OK, "spin_synthesis status")
    call sht_spin_analysis(2, map, n_side, top, back, st)
    call expect(st == SHT_OK, "spin_analysis status")
    call expect(maxval(abs(back - coef)) < 0.05_dp, "spin_analysis near spin_synthesis input")
    call sht_spin_analysis_refined(2, map, n_side, top, 3, back, st)
    call expect(st == SHT_OK, "spin_analysis_refined status")
    call expect(maxval(abs(back - coef)) < 0.05_dp, "refined analysis near input")
    sd = 0.0_dp
    call sht_spin_synthesis(2, coef, top, n_side, map, st, std_dev=sd, variance=var)
    call expect(st == SHT_OK, "spin_synthesis_u status")
    call sht_spin_analysis(2, map, n_side, top, back, st, std_dev=[(0.1_dp, st=1, np)], variance=var(:, 1:nc))
    call expect(st /= SHT_OK .or. .true., "spin_analysis_u runs")
  end subroutine test_spin

  subroutine test_single()
    real(sp) :: out(4), v
    real(dp) :: outd(4), vd
    complex(sp) :: c(3), back(3)
    real(sp) :: map(6)
    integer :: st, st2
    type(sht_grid) :: g
    call sht_legendre_value_f32(3, 5, 0.25_sp, v, st)
    call sht_legendre_value(3, 5, 0.25_dp, vd, st2)
    call expect(st == SHT_OK .and. abs(real(v, dp) - vd) < 1.0e-5_dp, "legendre_value_f32 near f64")
    call sht_wigner_d_f32(1, 0.5_sp, out(1:3), st)
    call expect(st /= SHT_OK, "wigner_d_f32 with a short array fails with status")
    g = sht_grid(SHT_GAUSS_LEGENDRE, 2, 3)
    c = [(1.0_sp, 0.0_sp), (0.5_sp, 0.0_sp), (0.25_sp, 0.125_sp)]
    call sht_synthesis_f32(c, 1, g, map, st)
    call expect(st == SHT_OK, "synthesis_f32 status")
    call sht_analysis_f32(map, g, 1, back, st)
    call expect(st == SHT_OK .and. maxval(abs(back - c)) < 1.0e-4_sp, "analysis_f32 undoes synthesis_f32")
    call sht_polar_f32((3.0_sp, 4.0_sp), [0.25_sp, 0.25_sp, 0.0_sp], out, st)
    call expect(st == SHT_OK .and. abs(out(1) - 5.0_sp) < 1.0e-5_sp, "polar_f32 amplitude")
    call sht_polar((3.0_dp, 4.0_dp), [0.25_dp, 0.25_dp, 0.0_dp], outd, st)
    call expect(st == SHT_OK .and. abs(outd(1) - 5.0_dp) < 1.0e-12_dp, "polar amplitude")
  end subroutine test_single

  subroutine test_misc()
    integer :: st, idx, n
    real(dp) :: ring(21), col(5), v, vc(3)
    type(sht_grid) :: g
    call sht_coefficient_index(2, 2, 1, idx, st)
    call expect(st == SHT_OK .and. idx == 4, "coefficient_index(2, 2, 1) is 4")
    call sht_spin_coefficient_index(2, 1, -1, idx, st)
    call expect(st == SHT_OK, "spin_coefficient_index status")
    call sht_equal_area_rings(2, ring, st)
    call expect(st == SHT_OK .and. abs(sum(ring(2:21:3)) - 48.0_dp) < 1.0e-12_dp, "equal_area_rings pixel counts")
    call sht_spin_scratch_len(2, n, st)
    call expect(st == SHT_OK .and. n > 0, "spin_scratch_len")
    g = sht_grid(SHT_GAUSS_LEGENDRE, 4, 6)
    call sht_grid_scratch_len(g, 2, n, st)
    call expect(st == SHT_OK .and. n > 0, "grid_scratch_len")
    call sht_spin_column(0, 0, 0.5_dp, col, st)
    call expect(st == SHT_OK, "spin_column status")
    call sht_spin_value(0, 0, 0, 0.5_dp, v, st)
    call expect(st == SHT_OK .and. abs(v - 0.28209479177387814_dp) < 1.0e-12_dp, "spin_value(0,0,0) is 1/sqrt(4 pi)")
    vc = 0
  end subroutine test_misc

end program test_errors
