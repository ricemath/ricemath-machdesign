// Command spring shows a plain call, an error and an uncertain call.
package main

import (
	"errors"
	"fmt"

	machdesign "github.com/ricemath/ricemath-machdesign/go"
)

func main() {
	tau, _ := machdesign.HelicalSpringStress(100, 0.016, 0.002)
	fmt.Printf("stress: %.4e Pa\n", tau)

	_, err := machdesign.HelicalSpringStress(100, 0.016, 0)
	var e *machdesign.Error
	if errors.As(err, &e) {
		fmt.Println("error:", e.Kind, e.Name, "|", err)
	}

	u, _ := machdesign.HelicalSpringStressU(machdesign.Exact(100), machdesign.Exact(0.016),
		machdesign.Measured{Value: 0.002, StdDev: 0.00001})
	fmt.Printf("uncertain: %.4e +/- %.2e Pa\n", u.Value, u.StdDev)
}
