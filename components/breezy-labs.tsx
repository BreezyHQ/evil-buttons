/**
 * BreezyLabs' app icon: three slabs leaning up and to the right on a rounded
 * tile, the top one pink. Light tile on dark pages, black tile on light ones.
 */
export function BreezyLabsLogo({ className }: { className?: string }) {
  return (
    <svg viewBox="0 0 1760 1750" aria-hidden className={className}>
      <rect width="1760" height="1750" rx="410" className="fill-[#181918] dark:fill-[#d4d2d3]" />
      <g transform="translate(365 335)">
        <path
          fill="#f1acb4"
          d="M325 250Q325 208 372 195L930 65Q993 55 993 115L993 245Q993 285 950 300L400 445Q325 455 325 385Z"
        />
        <path
          className="fill-[#f6f5f5] dark:fill-[#191918]"
          d="M86 520Q86 480 130 470L285 437Q345 430 345 480L345 528L925 382Q992 372 992 440L992 545Q992 590 940 601L330 735Q305 738 303 710L140 746Q86 752 86 700ZM64 825Q64 795 95 787L170 771Q215 767 215 810L215 853L930 687Q992 678 992 740L992 830Q992 880 945 899L120 1088Q64 1094 64 1040Z"
        />
      </g>
    </svg>
  );
}
