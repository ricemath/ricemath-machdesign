Imports System
Imports System.Collections.Generic
Imports System.Diagnostics
Imports System.Globalization
Imports System.IO
Imports System.Linq
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports Ricemath.Machdesign

' Tests of Visual Basic calls into the assembly Ricemath.Machdesign. The project has no test framework:
' each test is a named function and the program exits with 1 when one fails.
Module Program
    Private ReadOnly Failures As New List(Of String)()
    Private Passed As Integer
    Private Const Tolerance As Double = 0.000000001

    Function Main() As Integer
        Dim root As String = FindRoot()
        Run("numbers: von Mises stress and bolt torque equal the reference rows", Sub() NumbersTest(root))
        Run("structure: Mohr circle result equals the reference row", Sub() StructureTest(root))
        Run("measured number: value, standard deviation and note", AddressOf MeasuredTest)
        Run("error: kind and argument of a rejected input", AddressOf ErrorTest)
        Run("page: each function name exists in the assembly", Sub() NamesTest(root))
        Run("page: the example runs and prints its output", Sub() ExampleTest(root))
        Console.WriteLine("machdesign vb: " & Passed.ToString(CultureInfo.InvariantCulture) & " tests passed, " & Failures.Count.ToString(CultureInfo.InvariantCulture) & " failed")
        For Each failure As String In Failures
            Console.Error.WriteLine("FAIL " & failure)
        Next
        Return If(Failures.Count = 0, 0, 1)
    End Function

    Private Sub Run(name As String, body As Action)
        Try
            body()
            Passed += 1
        Catch problem As Exception
            Failures.Add(name & ": " & problem.Message)
        End Try
    End Sub

    Private Sub Ensure(condition As Boolean, message As String)
        If Not condition Then
            Throw New InvalidOperationException(message)
        End If
    End Sub

    Private Sub Near(got As Double, expected As Double, label As String)
        Ensure(Math.Abs(got - expected) / Math.Abs(expected) < Tolerance, label & ": " & got.ToString("R", CultureInfo.InvariantCulture) & " differs from " & expected.ToString("R", CultureInfo.InvariantCulture))
    End Sub

    Private Function Numbers(text As String) As Double()
        Return text.Split(","c).Select(Function(v) Double.Parse(v, NumberStyles.Float, CultureInfo.InvariantCulture)).ToArray()
    End Function

    ' The row of tests/data/*.tsv with this name: input values, then output values.
    Private Function Row(root As String, name As String) As Double()()
        For Each tsv As String In Directory.GetFiles(System.IO.Path.Combine(root, "tests", "data"), "*.tsv")
            For Each line As String In File.ReadAllLines(tsv)
                Dim cols As String() = line.Split(ControlChars.Tab)
                If cols.Length >= 3 AndAlso cols(0) = name Then
                    Return New Double()() {Numbers(cols(1)), Numbers(cols(2))}
                End If
            Next
        Next
        Throw New InvalidOperationException("no reference row " & name)
    End Function

    Private Sub NumbersTest(root As String)
        Dim a As Double()() = Row(root, "von_mises_stress0")
        Near(Machdesign.VonMisesStress(a(0)(0), a(0)(1), a(0)(2), a(0)(3), a(0)(4), a(0)(5)), a(1)(0), "von_mises_stress0")
        Dim b As Double()() = Row(root, "bolt_torque0")
        Near(Machdesign.BoltTorque(b(0)(0), b(0)(1), b(0)(2)), b(1)(0), "bolt_torque0")
    End Sub

    Private Sub StructureTest(root As String)
        For Each name As String In New String() {"mohr_circle_2d0", "mohr_circle_2d1"}
            Dim r As Double()() = Row(root, name)
            Dim result As Machdesign.MohrCircle2dResult = Machdesign.MohrCircle2d(r(0)(0), r(0)(1), r(0)(2))
            Near(result.CentrePa, r(1)(0), name & " centre")
            Near(result.RadiusPa, r(1)(1), name & " radius")
            Near(result.Sigma1Pa, r(1)(2), name & " sigma1")
            Near(result.Sigma2Pa, r(1)(3), name & " sigma2")
            Near(result.TauMaxPa, r(1)(4), name & " tau max")
            Near(result.ThetaPRad, r(1)(5), name & " theta")
        Next
    End Sub

    Private Sub MeasuredTest()
        Dim a As Uncertain = Machdesign.BoltTorque(New Measured(0.2, 0.02), 0.01, 1000.0)
        Ensure(Math.Abs(a.Value - 2.0) < 0.000000000001 AndAlso Math.Abs(a.StdDev - 0.2) < 0.000000000001, "bolt torque")
        Ensure(a.Warning Is Nothing, "no note expected")
        Dim exact As Uncertain = Machdesign.BoltTorque(New Measured(0.2, 0.0), 0.01, 1000.0)
        Ensure(exact.Value = Machdesign.BoltTorque(0.2, 0.01, 1000.0) AndAlso exact.StdDev = 0.0, "exact input")
    End Sub

    Private Sub ErrorTest()
        Dim caught As MachdesignException = Nothing
        Try
            Machdesign.BoltTorque(0.2, 0.01, -1.0)
        Catch problem As MachdesignException
            caught = problem
        End Try
        Ensure(caught IsNot Nothing, "no MachdesignException was thrown")
        Ensure(caught.Kind = "OutOfRange" AndAlso caught.Argument = "force", caught.Kind & " " & caught.Argument)
        Ensure(caught.Reason.Length > 0, "empty reason")
    End Sub

    Private Sub NamesTest(root As String)
        Dim page As String = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
        Dim methods As New HashSet(Of String)(GetType(Machdesign).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim section As String = page.Substring(page.IndexOf("<!-- functions:start -->", StringComparison.Ordinal), page.IndexOf("<!-- functions:end -->", StringComparison.Ordinal) - page.IndexOf("<!-- functions:start -->", StringComparison.Ordinal))
        Dim count As Integer = 0
        For Each line As String In section.Split(ControlChars.Lf)
            Dim m As Match = Regex.Match(line, "^- `(\w+)`:")
            If m.Success Then
                Ensure(methods.Contains(m.Groups(1).Value), "the page names a function that does not exist: " & m.Groups(1).Value)
                count += 1
            End If
        Next
        Ensure(count > 50, "only " & count.ToString(CultureInfo.InvariantCulture) & " names on the page")
    End Sub

    Private Sub ExampleTest(root As String)
        Dim page As String = File.ReadAllText(Path.Combine(root, "vb", "README.md"))
        Ensure(Not page.Contains("nuget.org", StringComparison.OrdinalIgnoreCase), "the page names a registry")
        Dim blocks As List(Of Match) = Regex.Matches(page, "```(\w+)\n(.*?)```", RegexOptions.Singleline).Cast(Of Match)().ToList()
        Dim code As String = blocks.First(Function(b) b.Groups(1).Value = "vb" AndAlso b.Groups(2).Value.Contains("' example", StringComparison.Ordinal)).Groups(2).Value
        Dim expected As String = blocks.First(Function(b) b.Groups(1).Value = "text").Groups(2).Value
        Dim dir As String = Path.Combine(root, "target", "vb", "page-example")
        If Directory.Exists(dir) Then
            Directory.Delete(dir, True)
        End If
        Directory.CreateDirectory(dir)
        Dim project As String = Path.Combine(root, "csharp", "Ricemath.Machdesign", "Ricemath.Machdesign.csproj")
        File.WriteAllText(Path.Combine(dir, "PageExample.vbproj"), "<Project Sdk=""Microsoft.NET.Sdk"">" & vbLf &
            "  <PropertyGroup><OutputType>Exe</OutputType><TargetFramework>net10.0</TargetFramework><OptionStrict>On</OptionStrict><OptionExplicit>On</OptionExplicit><RestoreSources></RestoreSources></PropertyGroup>" & vbLf &
            "  <ItemGroup><ProjectReference Include=""" & project & """ /></ItemGroup>" & vbLf & "</Project>" & vbLf)
        File.WriteAllText(Path.Combine(dir, "Program.vb"), code)
        Dim info As New ProcessStartInfo("dotnet", "run --project PageExample.vbproj") With {.WorkingDirectory = dir, .RedirectStandardOutput = True, .RedirectStandardError = True}
        info.Environment("DOTNET_NOLOGO") = "1"
        Using process As Process = Process.Start(info)
            Dim output As String = process.StandardOutput.ReadToEnd()
            Dim err As String = process.StandardError.ReadToEnd()
            process.WaitForExit()
            Ensure(process.ExitCode = 0, "example failed: " & output & err)
            Ensure(output.Replace(vbCrLf, vbLf, StringComparison.Ordinal) = expected, "output differs from the page:" & vbLf & output)
        End Using
    End Sub

    Private Function FindRoot() As String
        Dim dir As DirectoryInfo = New DirectoryInfo(AppContext.BaseDirectory)
        While dir IsNot Nothing
            If File.Exists(Path.Combine(dir.FullName, "capi", "include", "ricemath_machdesign.h")) Then
                Return dir.FullName
            End If
            dir = dir.Parent
        End While
        Throw New InvalidOperationException("repository root not found")
    End Function
End Module
