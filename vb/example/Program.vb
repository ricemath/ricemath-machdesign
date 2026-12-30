' example
Imports System
Imports System.Globalization
Imports Ricemath.Machdesign

Module Program
    Sub Main()
        Dim stress As Double = Machdesign.VonMisesStress(80.0E6, -20.0E6, 30.0E6, 25.0E6, -10.0E6, 15.0E6)
        Console.WriteLine(stress.ToString("F1", CultureInfo.InvariantCulture))

        ' A Measured argument (value and standard deviation) gives an Uncertain result.
        Dim torque As Uncertain = Machdesign.BoltTorque(0.2, 0.01, New Measured(10000.0, 100.0))
        Console.WriteLine(torque.Value.ToString("F1", CultureInfo.InvariantCulture) & " " & torque.StdDev.ToString("F2", CultureInfo.InvariantCulture))

        ' An error has a kind, an argument and a reason.
        Try
            Machdesign.BoltTorque(0.2, 0.01, -1.0)
        Catch failure As MachdesignException
            Console.WriteLine(failure.Kind & " " & failure.Argument)
        End Try
    End Sub
End Module
