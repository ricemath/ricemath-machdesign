# Calibration sets

This library ships no calibration set yet: the list is empty.

A calibration set holds the fitted coefficients of one relation from one paper, with a key, the scatter of the
relation (in dex; 0 when the paper gives none), the range of the fit and the citation. The rule: a set is shipped
only when the source was read and the reading is equal to the planner record. When two papers give different
numbers for one quantity, each is a named set; the documentation says which paper each set follows and does not say
which one is right. You can make a set of your own with a struct expression or change a copy of a named set.
