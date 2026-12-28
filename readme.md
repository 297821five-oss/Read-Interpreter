THIS README IS NOT STRUCTURED TO BE READ PROPERLY ON THE REPOS MAIN PAGE. PLEASE OPEN THE ACTUAL FILE.
(SORRY FOR THE INCONVIENCE I DON'T KNOW WHAT I'M DOING ON HERE)

Read is a new language written entirely in Rust. It is read as you would in English and follows top down instruction order similar to Asm.
It is in early development and will be used in future projects that I will not name currently.
So far it is in "toy interpreter stage" but in the future I would like it to be a fully fledged language.
To run the example file run:

cargo run --quiet -- Example.read

while pwd returns the interpreters src folder.

(--quiet is optional. It only removes screen clutter from Rustc)

Read Syntax and Usage:


Make

Make is used to declare a new variable. Type definition is not needed and automatically handled.

(Use)
text
-- Make x = 4
-- Make x = true
-- Make x = "Hi" 
-- Make x = 'a'


Operators

The Read operators consist of the English-language instructions, rather than the regular symbols. Such as Add, Sub, Mul, Div. To perform the operation you must use the english word for that operation because you're not using the symbol. Using an operator outside of a Print statement does NOT print it automatically. The main use of operators outside of Print is for variable mutation or for whatever use you'd like.
(Use)
text
-- Add 5 to 5
-- Sub 5 from 10 (make sure you have the main number second as the operation is done with (val2) - (val1) since it is read that way.
-- Mul 5 by 2
-- Div 10 by 2


Print

Print is pretty self explanatory. However to print numeric operations such as Addition, Subtraction, etc; you use a mode. A mode is used via ":". Currently the modes are only in use for print however it will be implemented into other features in the future.
(Use)
text
-- Print x(variable must be in scope and properly declared)
-- Print "Hello World"
-- Print 'a'
-- Print : (operator) 2 (to, from, by) 3
-- Print : (operator) (var) (to, from, by) (var)


If, IfElse, Else, EndIf

If, IfElse, and Else are used just like python(Pythons if are used as if : however Read uses [ instead of :) but unlike python the Else is a required statement after your If, IfElse block.
EndIf is pretty self explanatory as it marks the end of your block and moves onto the next instructions.
Currently If, IfElse, and Else cannot be used to compare string, char, or boolean types but will be added in the near future.
However to compare it is standard like other languages. (==, =/=, <= >=, < >)
For your required Else branch, you don't use the If or IfElse's opening bracket. Instead you use an arrow(->)
(Use)
text
-- If x == 4 [
--     Print "x = 4"
-- Else ->
--     Print "x =/= 4"
-- EndIf
-------------------------------
-- If x == 4 [
--     Print "x = 4"
-- IfElse x == 5 [
--     Print "x = 5"
-- Else ->
--     Print "x is neither 4 nor 5" 
-- EndIf


Referencing Variables

To reference a variable for mutation you will use an ampersand(&).
The language is written in Rust but doesn't require a variable to be explicitly mutatable :)
However just passing a regular variable will access it's literal value through the identifier, but will NOT change the value assigned to the identifier.
(References can only be used for the Add operation for right now.)
(Use)
text
-- Make x = 4
-- Print x
-- Add 6 to &x
-- Print x
this would print:
 4
 10


Note:

There is no comment implementation yet. I used -- to indicate the start of lines in an actual Read file.
if you try to use -- for comments it will not work.
