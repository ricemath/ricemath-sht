Imports RiceMath.Sht

Module Example
    Sub Main()
        Console.WriteLine("index=" & Sht.CoefficientIndex(2, 2, 1))
        Dim power As Double() = Sht.PowerSpectrum(New ReadOnlySpan(Of Double)(New Double() {1.0625, 0.0}), 0)
        Console.WriteLine("power=" & power(0))
    End Sub
End Module
