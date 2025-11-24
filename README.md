# Build
Build it for x86_64-unknown-none target. Do not static link it.

# Bug

Current Output:
```
abhe@jarvis:~/code/rust/km$ ./main
$ /bin/ls
Cargo.lock  Cargo.toml	main  main.o  main.s  shell  src  target  trace.log  trace1.log
�bin/ls
Cargo.lock  Cargo.toml	main  main.o  main.s  shell  src  target  trace.log  trace1.log
�bin/ls
Cargo.lock  Cargo.toml	main  main.o  main.s  shell  src  target  trace.log  trace1.log
�
 �
  �
   �
    �
```

Expected Output:
```
abhe@jarvis:~/code/rust/km$ ./main
$ /bin/ls
Cargo.lock  Cargo.toml	main  main.o  main.s  shell  src  target  trace.log  trace1.log
$ /bin/ls
Cargo.lock  Cargo.toml	main  main.o  main.s  shell  src  target  trace.log  trace1.log
$ /bin/ls
Cargo.lock  Cargo.toml	main  main.o  main.s  shell  src  target  trace.log  trace1.log
```
