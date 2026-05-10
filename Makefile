main: main.o
	gcc -o main main.o

main.o: main.rs
	rustc --emit=obj -C opt-level=z -C panic="abort" main.rs

