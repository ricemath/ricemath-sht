! Replays the cases of tests/fixtures/values.tsv through the Fortran binding.
program test_fixtures
  use, intrinsic :: iso_fortran_env, only: dp => real64
  use ricemath_sht
  implicit none
  integer, parameter :: LINE_LEN = 8192
  character(len=*), parameter :: PATH = "../tests/fixtures/values.tsv"
  integer :: unit, ios, checked, failed, t1, t2, t3, t4
  character(len=LINE_LEN) :: line
  character(len=:), allocatable :: name, args, vals, scale_text
  real(dp) :: scale

  checked = 0
  failed = 0
  open (newunit=unit, file=PATH, status="old", action="read", iostat=ios)
  if (ios /= 0) then
    print "(a)", "cannot open "//PATH
    error stop 2
  end if
  do
    read (unit, "(a)", iostat=ios) line
    if (ios /= 0) exit
    if (line(1:1) == "#" .or. line(1:8) == "function") cycle
    t1 = index(line, achar(9))
    t2 = t1 + index(line(t1 + 1:), achar(9))
    t3 = t2 + index(line(t2 + 1:), achar(9))
    t4 = t3 + index(line(t3 + 1:), achar(9))
    name = line(:t1 - 1)
    args = line(t1 + 1:t2 - 1)
    vals = line(t3 + 1:t4 - 1)
    scale_text = trim(line(t4 + 1:))
    scale = 1.0_dp
    if (len_trim(scale_text) > 0) read (scale_text, *) scale
    call run_case(name, args, vals, scale)
  end do
  close (unit)
  print "(a,i0,a,i0,a)", "fixtures: ", checked, " cases checked, ", failed, " failed"
  if (failed > 0 .or. checked < 300) error stop 1

contains

  function numbers(text) result(x)
    character(len=*), intent(in) :: text
    real(dp), allocatable :: x(:)
    character(len=len(text)) :: work
    integer :: i, n
    logical :: in_token
    work = text
    do i = 1, len(work)
      if (work(i:i) == ";" .or. work(i:i) == ",") work(i:i) = " "
    end do
    n = 0
    in_token = .false.
    do i = 1, len_trim(work)
      if (work(i:i) /= " " .and. .not. in_token) n = n + 1
      in_token = work(i:i) /= " "
    end do
    allocate (x(n))
    if (n > 0) read (work, *) x
  end function numbers

  subroutine compare(label, got, want, tol_scale)
    character(len=*), intent(in) :: label
    real(dp), intent(in) :: got(:), want(:), tol_scale
    checked = checked + 1
    if (size(got) /= size(want)) then
      failed = failed + 1
      print "(a,a,a)", "FAIL ", label, ": length differs"
      return
    end if
    if (any(abs(got - want) > 1.0e-10_dp*tol_scale + 1.0e-300_dp)) then
      failed = failed + 1
      print "(a,a,a,es12.4)", "FAIL ", label, ": largest difference ", maxval(abs(got - want))
    end if
  end subroutine compare

  subroutine run_case(name, args, vals, scale)
    character(len=*), intent(in) :: name, args, vals
    real(dp), intent(in) :: scale
    real(dp), allocatable :: a(:), w(:), r(:), var(:)
    complex(dp), allocatable :: c(:)
    real(dp) :: v
    integer :: st, n, i, semi
    type(sht_grid) :: g

    w = numbers(vals)
    select case (name)
    case ("gauss_legendre_rings")
      a = numbers(args)
      n = nint(a(1))
      allocate (r(2*n))
      call sht_gauss_legendre_rings(r(:n), r(n + 1:), st)
      call check_status(name, st)
      call compare(name, r, w, scale)
    case ("equal_area_rings")
      a = numbers(args)
      allocate (r(3*(4*nint(a(1)) - 1)))
      call sht_equal_area_rings(nint(a(1)), r, st)
      call check_status(name, st)
      call compare(name, r, w, scale)
    case ("legendre_column")
      a = numbers(args)
      allocate (r(nint(a(2)) - nint(a(1)) + 1))
      call sht_legendre_column(nint(a(1)), a(3), r, st)
      call check_status(name, st)
      call compare(name, r, w, scale)
    case ("legendre_value")
      a = numbers(args)
      call sht_legendre_value(nint(a(1)), nint(a(2)), a(3), v, st)
      call check_status(name, st)
      call compare(name, [v], w, scale)
    case ("ring_weights")
      semi = index(args, ";")
      select case (args(:semi - 1))
      case ("clenshaw_curtis"); g%kind = SHT_CLENSHAW_CURTIS
      case ("fejer"); g%kind = SHT_FEJER
      case ("driscoll_healy"); g%kind = SHT_DRISCOLL_HEALY
      case default; g%kind = SHT_GAUSS_LEGENDRE
      end select
      a = numbers(args(semi + 1:))
      g%count = nint(a(1))
      allocate (r(g%count), var(g%count))
      call sht_ring_weights(g, var, r, st)
      call check_status(name, st)
      call compare(name, r, w, scale)
    case ("synthesis_at")
      a = numbers(args)
      n = (nint(a(1)) + 1)*(nint(a(1)) + 2)/2
      allocate (c(n))
      do i = 1, n
        c(i) = cmplx(a(3 + 2*i - 1), a(3 + 2*i), dp)
      end do
      call sht_synthesis_at(c, nint(a(1)), a(2), a(3), v, st)
      call check_status(name, st)
      call compare(name, [v], w, scale)
    case ("power_spectrum")
      a = numbers(args)
      n = (nint(a(1)) + 1)*(nint(a(1)) + 2)/2
      allocate (c(n), r(nint(a(1)) + 1))
      do i = 1, n
        c(i) = cmplx(a(2*i), a(2*i + 1), dp)
      end do
      call sht_power_spectrum(c, nint(a(1)), r, st)
      call check_status(name, st)
      call compare(name, r, w, scale)
    case ("wigner_d")
      a = numbers(args)
      allocate (r((2*nint(a(1)) + 1)**2))
      call sht_wigner_d(nint(a(1)), a(2), r, st)
      call check_status(name, st)
      call compare(name, r, w, scale)
    case ("rotate")
      a = numbers(args)
      n = (nint(a(1)) + 1)*(nint(a(1)) + 2)/2
      allocate (c(n))
      do i = 1, n
        c(i) = cmplx(a(4 + 2*i - 1), a(4 + 2*i), dp)
      end do
      call sht_rotate(c, nint(a(1)), a(2), a(3), a(4), st)
      call check_status(name, st)
      allocate (r(2*n))
      do i = 1, n
        r(2*i - 1) = real(c(i))
        r(2*i) = aimag(c(i))
      end do
      call compare(name, r, w, scale)
    case ("polar")
      a = numbers(args)
      allocate (r(4))
      call sht_polar(cmplx(a(1), a(2), dp), a(3:5), r, st)
      call check_status(name, st)
      call compare(name, r, w, scale)
    case ("spin_value")
      a = numbers(args)
      call sht_spin_value(nint(a(1)), nint(a(2)), nint(a(3)), a(4), v, st)
      call check_status(name, st)
      call compare(name, [v], w, scale)
    case default
      print "(a,a)", "FAIL unknown fixture function ", name
      failed = failed + 1
    end select
  end subroutine run_case

  subroutine check_status(name, st)
    character(len=*), intent(in) :: name
    integer, intent(in) :: st
    if (st /= SHT_OK) then
      failed = failed + 1
      print "(a,a,a,a)", "FAIL ", name, ": status ", sht_status_text(st)
    end if
  end subroutine check_status

end program test_fixtures
