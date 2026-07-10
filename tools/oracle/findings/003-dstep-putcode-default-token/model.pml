/* d_step whose FIRST statement is a printf hits putcode default arm
   (dstep.c:275): prints slash-star default 258 star-slash (258 = PRINT). */
init {
	d_step { printf("x\n"); skip }
}
