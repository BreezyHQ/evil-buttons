/** BreezyLabs' mark: three slabs leaning up and to the right, the top one pink. */
export function BreezyLabsMark({ className }: { className?: string }) {
  return (
    <svg viewBox="0 -20 900 900" aria-hidden className={className}>
      <path
        fill="#f9acba"
        d="M252 188Q252 145 296 133L845 2Q900 -8 900 48L900 158Q900 197 858 209L312 335Q252 346 252 288Z"
      />
      <path
        fill="currentColor"
        d="M10 398Q10 362 50 351L206 316Q248 308 248 350L248 390Q248 407 266 403L845 275Q900 266 900 320L900 425Q900 460 862 471L252 591Q218 596 218 560L218 550Q218 532 200 536L66 566Q10 574 10 522Z"
      />
      <path
        fill="currentColor"
        d="M0 660Q0 622 36 612L118 596Q158 590 158 630L158 652Q158 668 176 665L842 533Q900 524 900 578L900 672Q900 708 858 718L68 857Q0 866 0 802Z"
      />
    </svg>
  );
}
