/* A NON-active proctype with a header priority, started via run. The oracle
   sets P-priority from the run weight (default 1), not the header. */
proctype P() priority 2 { skip }
init { run P() }
