// Command readme is the example of go/README.md.
package main

import (
	"errors"
	"fmt"

	machdesign "github.com/ricemath/ricemath-machdesign/go"
)

func main() {
	tau, err := machdesign.HelicalSpringStress(100, 0.016, 0.002)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("shear stress: %.4g Pa\n", tau)

	force, _ := machdesign.NewMeasured(100, 2)
	u, err := machdesign.HelicalSpringStressU(force, machdesign.Exact(0.016), machdesign.Exact(0.002))
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("with uncertainty: %.4g +/- %.3g Pa\n", u.Value, u.StdDev)

	_, err = machdesign.HelicalSpringStress(100, 0, 0.002)
	var e *machdesign.Error
	if errors.As(err, &e) {
		fmt.Printf("error: %v (kind %v, argument %s, out of range %t)\n",
			err, e.Kind, e.Argument, errors.Is(err, machdesign.ErrOutOfRange))
	}
}
