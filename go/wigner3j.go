package sht

// Wigner 3j symbols, Clebsch-Gordan coefficients and Gaunt coefficients (src/wigner3j/mod.rs).
// The method is the three-term recurrence of the symbol in its third degree. All arithmetic
// inside is float64; the result is rounded to T. Degrees are int, orders are int.

import "math"

const (
	w3jMaxDegree = 1023
	w3jMaxThird  = 2046
	w3jBig       = 1e100
	w3jTiny      = 1e-100
)

// coupling holds the constants of one family (j1, j2, m1, m2 fixed).
type coupling struct {
	jmin                    int
	d2, s2, m3, m3sq, a, dm float64
	start, sign             float64
}

func newCoupling(j1, j2, m1, m2 int) coupling {
	m3 := -(m1 + m2)
	f1, f2 := float64(j1), float64(j2)
	jmin := j1 - j2
	if jmin < 0 {
		jmin = -jmin
	}
	if m3 > jmin {
		jmin = m3
	} else if -m3 > jmin {
		jmin = -m3
	}
	c := coupling{
		jmin: jmin,
		d2:   (f1 - f2) * (f1 - f2),
		s2:   (f1 + f2 + 1) * (f1 + f2 + 1),
		m3:   float64(m3),
		m3sq: float64(m3) * float64(m3),
		a:    f1*(f1+1) - f2*(f2+1),
		dm:   float64(m2 - m1),
		sign: 1,
	}
	if j1 != 0 {
		c.start = float64(m1) / math.Sqrt(f1*(f1+1))
	}
	if ((j1+j2+m3)%2+2)%2 == 1 {
		c.sign = -1
	}
	return c
}

func (c *coupling) e(j float64) float64 {
	q := j * j
	return math.Sqrt(math.Max((q-c.d2)*(c.s2-q)*(q-c.m3sq), 0))
}

func (c *coupling) f(j float64) float64 {
	return (2*j + 1) * (j*(j+1)*c.dm - c.a*c.m3)
}

func (c *coupling) up(j, cur, prev float64) float64 {
	return -(c.f(j)*cur + (j+1)*c.e(j)*prev) / (j * c.e(j+1))
}

func (c *coupling) down(j, cur, next float64) float64 {
	return -(c.f(j)*cur + j*c.e(j+1)*next) / ((j + 1) * c.e(j))
}

func (c *coupling) oscillates(j float64) bool {
	f := c.f(j)
	return f*f < 4*j*(j+1)*c.e(j)*c.e(j+1)
}

// span gives the first and last index of the oscillating range.
func (c *coupling) span(n int) (first, last int, ok bool) {
	for i := 0; i < n; i++ {
		if c.oscillates(float64(c.jmin + i)) {
			if !ok {
				first = i
			}
			last, ok = i, true
		}
	}
	return first, last, ok
}

func (c *coupling) nextUp(i int, cur, prev float64) float64 {
	if i == 0 && c.jmin == 0 {
		return c.start
	}
	return c.up(float64(c.jmin+i), cur, prev)
}

func w3jScale(b []float64, from, to int, f float64) {
	for i := from; i < to && i < len(b); i++ {
		b[i] *= f
	}
}

func (c *coupling) forward(buf []float64, n int) {
	prev, cur := 0.0, 1.0
	buf[0] = cur
	for i := 0; i < n-1; i++ {
		next := c.nextUp(i, cur, prev)
		prev, cur = cur, next
		if math.Abs(cur) > w3jBig {
			w3jScale(buf, 0, i+1, w3jTiny)
			cur *= w3jTiny
			prev *= w3jTiny
		}
		buf[i+1] = cur
	}
}

func (c *coupling) backward(buf []float64, n, kc int) {
	next, cur := 0.0, 1.0
	buf[n-1] = cur
	for i := n - 1; i >= kc; i-- {
		prev := c.down(float64(c.jmin+i), cur, next)
		next, cur = cur, prev
		buf[i-1] = cur
		if math.Abs(cur) > w3jBig {
			w3jScale(buf, i-1, n, w3jTiny)
			cur *= w3jTiny
			next *= w3jTiny
		}
	}
}

func (c *coupling) upward(buf []float64, fw *[3]float64, kc int) {
	base := kc - 1
	store := func(i int, v float64) {
		if i < base {
			buf[i] = v
		} else if i-base < 3 {
			fw[i-base] = v
		}
	}
	prev, cur := 0.0, 1.0
	store(0, cur)
	for i := 0; i <= kc; i++ {
		next := c.nextUp(i, cur, prev)
		prev, cur = cur, next
		if math.Abs(cur) > w3jBig {
			end := i + 1
			if base < end {
				end = base
			}
			w3jScale(buf, 0, end, w3jTiny)
			for k := range fw {
				fw[k] *= w3jTiny
			}
			cur *= w3jTiny
			prev *= w3jTiny
		}
		store(i+1, cur)
	}
}

func (c *coupling) joined(buf []float64, n, kc int) {
	c.backward(buf, n, kc)
	var fw [3]float64
	c.upward(buf, &fw, kc)
	base := kc - 1
	bestW, bestF := 0.0, 1.0
	for o, f := range fw {
		b := buf[base+o]
		if w := math.Abs(f) * math.Abs(b); w > bestW {
			bestW, bestF = w, b/f
		}
	}
	w3jScale(buf, 0, base, bestF)
}

func (c *coupling) normalise(buf []float64, n int) {
	sum := 0.0
	for i := 0; i < n; i++ {
		sum += (2*float64(c.jmin+i) + 1) * buf[i] * buf[i]
	}
	factor := 1 / math.Sqrt(sum)
	if (buf[n-1] < 0) != (c.sign < 0) {
		factor = -factor
	}
	w3jScale(buf, 0, n, factor)
}

// w3jFill fills buf with the symbols for j3 = jmin ..= j1+j2. The arguments must be valid.
func w3jFill(j1, j2, m1, m2 int, buf []float64) (jmin, count int) {
	c := newCoupling(j1, j2, m1, m2)
	top := j1 + j2
	if c.jmin > top {
		return c.jmin, 0
	}
	n := top - c.jmin + 1
	if n == 1 {
		buf[0] = c.sign / math.Sqrt(2*float64(c.jmin)+1)
		return c.jmin, 1
	}
	if a, b, ok := c.span(n); ok && n >= 4 {
		kc := (a + b) / 2
		if kc < 1 {
			kc = 1
		}
		if kc > n-2 {
			kc = n - 2
		}
		c.joined(buf, n, kc)
	} else {
		c.forward(buf, n)
	}
	c.normalise(buf, n)
	if m1 == 0 && m2 == 0 {
		for i := 0; i < n; i++ {
			if (j1+j2+c.jmin+i)%2 == 1 {
				buf[i] = 0
			}
		}
	}
	return c.jmin, n
}

func w3jCheckOrder(j, m int, name string) error {
	if m > j || -m > j {
		return &InvalidInputError{Name: name, Reason: "the order must satisfy |m| <= j"}
	}
	return nil
}

func w3jCheckDegree(j int, name string, limit int) error {
	if j < 0 || j > limit {
		return &InvalidInputError{Name: name, Reason: "exceeds supported degree"}
	}
	return nil
}

func w3jCheckFamily(j1, j2, m1, m2 int) error {
	if err := w3jCheckDegree(j1, "j1", w3jMaxDegree); err != nil {
		return err
	}
	if err := w3jCheckDegree(j2, "j2", w3jMaxDegree); err != nil {
		return err
	}
	if err := w3jCheckOrder(j1, m1, "m1"); err != nil {
		return err
	}
	return w3jCheckOrder(j2, m2, "m2")
}

func w3jCheckAll(j, m [3]int, names [6]string) error {
	for i := 0; i < 3; i++ {
		limit := w3jMaxDegree
		if i == 2 {
			limit = w3jMaxThird
		}
		if err := w3jCheckDegree(j[i], names[i], limit); err != nil {
			return err
		}
	}
	for i := 0; i < 3; i++ {
		if err := w3jCheckOrder(j[i], m[i], names[3+i]); err != nil {
			return err
		}
	}
	return nil
}

func w3jForbidden(j, m [3]int) bool {
	d := j[0] - j[1]
	if d < 0 {
		d = -d
	}
	return m[0]+m[1]+m[2] != 0 || j[2] < d || j[2] > j[0]+j[1]
}

func w3jSymbol(j, m [3]int) float64 {
	buf := make([]float64, 2*w3jMaxDegree+1)
	jmin, _ := w3jFill(j[0], j[1], m[0], m[1], buf)
	if j[2] < jmin {
		return 0
	}
	return buf[j[2]-jmin]
}

// Wigner3j gives the symbol (j1 j2 j3; m1 m2 m3). A forbidden combination gives 0. The limits are
// j1, j2 <= 1023 and j3 <= 2046. Errors: InvalidInputError naming j1, j2, j3, m1, m2 or m3.
func Wigner3j[T Float](j1, j2, j3, m1, m2, m3 int) (T, error) {
	j, m := [3]int{j1, j2, j3}, [3]int{m1, m2, m3}
	if err := w3jCheckAll(j, m, [6]string{"j1", "j2", "j3", "m1", "m2", "m3"}); err != nil {
		return 0, err
	}
	if w3jForbidden(j, m) || (m == [3]int{} && (j1+j2+j3)%2 == 1) {
		return 0, nil
	}
	return T(w3jSymbol(j, m)), nil
}

// Wigner3jRange gives the smallest j3 and the count of the family with j1, j2, m1, m2 fixed.
// Errors: InvalidInputError naming j1, j2, m1 or m2.
func Wigner3jRange(j1, j2, m1, m2 int) (j3Min, count int, err error) {
	if err := w3jCheckFamily(j1, j2, m1, m2); err != nil {
		return 0, 0, err
	}
	jmin := j1 - j2
	if jmin < 0 {
		jmin = -jmin
	}
	s := m1 + m2
	if s < 0 {
		s = -s
	}
	if s > jmin {
		jmin = s
	}
	count = j1 + j2 + 1 - jmin
	if count < 0 {
		count = 0
	}
	return jmin, count, nil
}

// Wigner3jAll fills out[i] with (j1 j2 j3; m1 m2 -m1-m2) for j3 = j3Min + i and gives j3Min.
// Errors: InvalidInputError as Wigner3jRange; LengthError naming out when len(out) != count.
func Wigner3jAll[T Float](j1, j2, m1, m2 int, out []T) (int, error) {
	jmin, count, err := Wigner3jRange(j1, j2, m1, m2)
	if err != nil {
		return 0, err
	}
	if len(out) != count {
		return 0, &LengthError{Name: "out", Expected: count, Found: len(out)}
	}
	buf := make([]float64, 2*w3jMaxDegree+1)
	w3jFill(j1, j2, m1, m2, buf)
	for i := range out {
		out[i] = T(buf[i])
	}
	return jmin, nil
}

// ClebschGordan gives (-1)^(j1-j2+m) sqrt(2j+1) (j1 j2 j; m1 m2 -m). Limits as Wigner3j.
// Errors: InvalidInputError naming j1, j2, j, m1, m2 or m.
func ClebschGordan[T Float](j1, m1, j2, m2, j, m int) (T, error) {
	if err := w3jCheckDegree(j1, "j1", w3jMaxDegree); err != nil {
		return 0, err
	}
	if err := w3jCheckDegree(j2, "j2", w3jMaxDegree); err != nil {
		return 0, err
	}
	if err := w3jCheckDegree(j, "j", w3jMaxThird); err != nil {
		return 0, err
	}
	for _, o := range []struct {
		j, m int
		n    string
	}{{j1, m1, "m1"}, {j2, m2, "m2"}, {j, m, "m"}} {
		if err := w3jCheckOrder(o.j, o.m, o.n); err != nil {
			return 0, err
		}
	}
	jj, mm := [3]int{j1, j2, j}, [3]int{m1, m2, -m}
	if w3jForbidden(jj, mm) {
		return 0, nil
	}
	phase := 1.0
	if ((j1+j2+m)%2+2)%2 == 1 {
		phase = -1
	}
	return T(phase * math.Sqrt(2*float64(j)+1) * w3jSymbol(jj, mm)), nil
}

// Gaunt gives the integral of Y1 Y2 Y3 (no conjugate). Odd l1+l2+l3 gives 0. Limits as Wigner3j.
// Errors: InvalidInputError naming l1, l2, l3, m1, m2 or m3.
func Gaunt[T Float](l1, l2, l3, m1, m2, m3 int) (T, error) {
	l, m := [3]int{l1, l2, l3}, [3]int{m1, m2, m3}
	if err := w3jCheckAll(l, m, [6]string{"l1", "l2", "l3", "m1", "m2", "m3"}); err != nil {
		return 0, err
	}
	if w3jForbidden(l, m) || (l1+l2+l3)%2 == 1 {
		return 0, nil
	}
	root := math.Sqrt(float64(2*l1+1) * float64(2*l2+1) * float64(2*l3+1) / (4 * math.Pi))
	return T(root * w3jSymbol(l, [3]int{}) * w3jSymbol(l, m)), nil
}
