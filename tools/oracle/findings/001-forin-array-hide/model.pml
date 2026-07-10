byte a[3];
active proctype P() {
	byte x;
	for (x in a) {
		a[x] = x
	}
}
