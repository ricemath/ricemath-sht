Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Sht

' Plain test program for the Visual Basic calls of the assembly RiceMath.Sht.
' Run it from the repository root. The exit code is not zero when a check fails.
Module Program
    Private Const Tolerance As Double = 0.000000000001

    Function Main() As Integer
        Dim failed As Integer = 0
        Dim names As String() = {"numbers", "single", "array", "structure", "uncertain", "error", "page"}
        Dim tests As Action() = {AddressOf Numbers, AddressOf SinglePrecision, AddressOf ArrayForm,
                                 AddressOf StructureForm, AddressOf Uncertain, AddressOf Errors, AddressOf PageNames}
        For i As Integer = 0 To tests.Length - 1
            Try
                tests(i)()
                Console.WriteLine("ok: " & names(i))
            Catch e As Exception
                failed += 1
                Console.Error.WriteLine("FAIL: " & names(i) & ": " & e.Message)
            End Try
        Next
        Return If(failed = 0, 0, 1)
    End Function

    Private Sub Check(ok As Boolean, message As String)
        If Not ok Then Throw New InvalidOperationException(message)
    End Sub

    Private Function D(s As String) As Double
        Return Double.Parse(s, CultureInfo.InvariantCulture)
    End Function

    Private Function Doubles(text As String) As Double()
        Dim parts As String() = text.Split(","c)
        Dim result(parts.Length - 1) As Double
        For i As Integer = 0 To parts.Length - 1
            result(i) = D(parts(i))
        Next
        Return result
    End Function

    ' The rows of the fixture file for one function: the same data that the C# tests replay.
    Private Function Rows(name As String) As List(Of String())
        Dim found As New List(Of String())
        For Each line As String In File.ReadAllLines("tests/fixtures/values.tsv")
            If line.StartsWith(name & vbTab, StringComparison.Ordinal) Then found.Add(line.Split(ControlChars.Tab))
        Next
        Check(found.Count > 0, "no fixture row for " & name)
        Return found
    End Function

    Private Sub Near(got As Double, want As Double, scale As Double, what As String)
        Check(Math.Abs(got - want) <= Tolerance * Math.Max(1.0, scale), what & ": " & got & " vs " & want)
    End Sub

    Private Function Scale(row As String()) As Double
        Return If(row(4).Length = 0, 1.0, D(row(4)))
    End Function

    ' Form: numbers only.
    Private Sub Numbers()
        For Each row As String() In Rows("legendre_value")
            Dim a As String() = row(1).Split(";"c)
            Dim got As Double = Sht.LegendreValue(Integer.Parse(a(0), CultureInfo.InvariantCulture), Integer.Parse(a(1), CultureInfo.InvariantCulture), D(a(2)))
            Check(Math.Abs(got - D(row(3))) <= 32768 * 2.220446049250313E-16 * Math.Max(1.0, Scale(row)), "legendre_value " & row(1))
        Next
        For Each row As String() In Rows("equal_area_rings")
            Dim got As Double() = Sht.EqualAreaRings(Integer.Parse(row(1), CultureInfo.InvariantCulture))
            Dim want As Double() = Doubles(row(3))
            Check(got.Length = want.Length, "equal_area_rings length")
            For i As Integer = 0 To got.Length - 1
                Near(got(i), want(i), Scale(row), "equal_area_rings")
            Next
        Next
    End Sub

    ' Form: Single.
    Private Sub SinglePrecision()
        For Each row As String() In Rows("legendre_value")
            Dim a As String() = row(1).Split(";"c)
            Dim x As Single = CSng(D(a(2)))
            Dim got As Single = Sht.LegendreValue(Integer.Parse(a(0), CultureInfo.InvariantCulture), Integer.Parse(a(1), CultureInfo.InvariantCulture), x)
            Dim exact As Double = Sht.LegendreValue(Integer.Parse(a(0), CultureInfo.InvariantCulture), Integer.Parse(a(1), CultureInfo.InvariantCulture), CDbl(x))
            Check(Math.Abs(CDbl(got) - exact) <= 0.00001 * Math.Max(1.0, Scale(row)), "single legendre_value " & row(1))
        Next
    End Sub

    ' Form: array. Visual Basic passes the span of an array.
    Private Sub ArrayForm()
        For Each row As String() In Rows("power_spectrum")
            Dim a As String() = row(1).Split(";"c)
            Dim coefficients As Double() = Doubles(a(1))
            Dim got As Double() = Sht.PowerSpectrum(New ReadOnlySpan(Of Double)(coefficients), Integer.Parse(a(0), CultureInfo.InvariantCulture))
            Dim want As Double() = Doubles(row(3))
            Check(got.Length = want.Length, "power_spectrum length")
            For i As Integer = 0 To got.Length - 1
                Near(got(i), want(i), Scale(row), "power_spectrum")
            Next
        Next
    End Sub

    ' Form: structure (a record with two arrays).
    Private Sub StructureForm()
        For Each row As String() In Rows("gauss_legendre_rings")
            Dim rings As Rings = Sht.GaussLegendreRings(Integer.Parse(row(1), CultureInfo.InvariantCulture))
            Dim want As Double() = Doubles(row(3))
            Dim n As Integer = rings.Cosines.Length
            Check(rings.Weights.Length = n AndAlso want.Length = 2 * n, "gauss_legendre_rings length")
            For i As Integer = 0 To n - 1
                Near(rings.Cosines(i), want(i), Scale(row), "cosine")
                Near(rings.Weights(i), want(n + i), Scale(row), "weight")
            Next
        Next
    End Sub

    ' Form: a measured number with a standard deviation.
    Private Sub Uncertain()
        For Each row As String() In Rows("polar")
            Dim a As String() = row(1).Split(";"c)
            Dim variance As Double() = {D(a(2)), D(a(3)), D(a(4))}
            Dim p As PolarResult = Sht.Polar(D(a(0)), D(a(1)), New ReadOnlySpan(Of Double)(variance))
            Dim want As Double() = Doubles(row(3))
            Near(p.Amplitude, want(0), Scale(row), "amplitude")
            Near(p.AmplitudeStdDev, want(1), Scale(row), "amplitude std dev")
            Near(p.Phase, want(2), Scale(row), "phase")
            Near(p.PhaseStdDev, want(3), Scale(row), "phase std dev")
        Next
    End Sub

    ' Form: a rejected input. The exception has the kind and the field.
    Private Sub Errors()
        Dim caught As ShtException = Nothing
        Try
            Sht.Synthesis(New ReadOnlySpan(Of Double)(New Double(1) {}), 1, New Grid(GridFamily.GaussLegendre, 2, 5))
        Catch e As ShtException
            caught = e
        End Try
        Check(caught IsNot Nothing, "no ShtException")
        Check(caught.Kind = ErrorKind.Length, "kind " & caught.Kind.ToString())
        Check(caught.Argument = "coefficients", "argument " & caught.Argument)
        Check(caught.Reason.Length > 0, "reason")
        Check(Sht.LegendreValue(0, 0, 0.5) > 0.0, "the process goes on after an error")
    End Sub

    ' Each function name on the page is a method of the assembly.
    Private Sub PageNames()
        Dim page As String = File.ReadAllText("vb/README.md")
        Dim methods As New HashSet(Of String)
        For Each m As MethodInfo In GetType(Sht).GetMethods(BindingFlags.Public Or BindingFlags.Static)
            methods.Add(m.Name)
        Next
        Dim count As Integer = 0
        For Each match As Match In Regex.Matches(page, "`Sht\.(\w+)")
            count += 1
            Dim name As String = match.Groups(1).Value
            Check(methods.Contains(name) OrElse (name.EndsWith("F32", StringComparison.Ordinal) AndAlso methods.Contains(name.Substring(0, name.Length - 3))), "not in the assembly: " & name)
        Next
        Check(count > 50, "the page names too few functions: " & count)
    End Sub
End Module
