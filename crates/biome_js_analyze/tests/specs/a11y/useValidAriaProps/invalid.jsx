/* should generate diagnostics */
var a = <input className="" aria-labell="" />;
var a = <div aria-="foobar" />;
var a = <div aria-labeledby="foobar" />;
var a = <div aria-skldjfaria-foo1="foobar" />;
var a = <div aria-skldjfaria-foo1="foobar" aria-skldjfaria-foo222="foobar" />;
var a = <input aria-describeby="hint" />;
var a = <div aria-Hidden="true" />;
/* two attributes are about as close, so the fix removes the attribute */
var a = <td aria-cowspan="2" />;
var a = <input aria-labelby="name-label" />;
/* the element already has the closest attribute, so the fix removes the attribute */
var a = <input aria-labelledby="name-label" aria-labeledby="name-label" />;
