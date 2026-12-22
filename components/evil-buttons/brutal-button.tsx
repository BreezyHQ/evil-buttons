"use client";

import * as React from "react";
import { Button } from "@ui-sdk/react/button";
import { cn } from "@/lib/utils";

export interface BrutalButtonProps extends React.ButtonHTMLAttributes<HTMLButtonElement> {
  color?: string;
  textColor?: string;
  hasBorder?: boolean;
  borderColor?: string;
  hasShadow?: boolean;
  shadowColor?: string;
  radius?: number;
}

export const BrutalButton = React.forwardRef<HTMLButtonElement, BrutalButtonProps>(
  (
    {
      className,
      color,
      textColor,
      hasBorder = true,
      borderColor,
      hasShadow = true,
      shadowColor,
      radius = 0,
      children,
      style,
      onClick,
      ...props
    },
    ref
  ) => {
    const customStyles = {
      "--btn-bg": color || "var(--background)",
      "--btn-text": textColor || "var(--foreground)",
      "--btn-border": hasBorder ? borderColor || "var(--foreground)" : "transparent",
      "--btn-shadow": shadowColor || "var(--foreground)",
      "--btn-radius": `${radius}px`,
      ...style,
    } as React.CSSProperties;

    return (
      <Button
        ref={ref}
        onClick={(event) => {
          onClick?.(event as React.MouseEvent<HTMLButtonElement>);
        }}
        className={cn(
          "inline-flex items-center justify-center px-6 py-3 font-bold transition-[translate,scale,box-shadow,background-color,border-color,color] duration-200 ease-out active:duration-100 motion-reduce:transition-none",
          hasBorder ? "border-2" : "border-0",
          hasShadow
            ? // The `after` margin moves with the button, so its edges can't slip out from under the cursor.
              "relative after:absolute after:-inset-1.5 after:content-[''] shadow-[4px_4px_0px_var(--btn-shadow)] hover:translate-x-[-2px] hover:translate-y-[-2px] hover:shadow-[6px_6px_0px_var(--btn-shadow)] active:translate-x-[4px] active:translate-y-[4px] active:shadow-[0px_0px_0px_var(--btn-shadow)]"
            : "active:scale-95",
          className
        )}
        style={{
          backgroundColor: "var(--btn-bg)",
          color: "var(--btn-text)",
          borderColor: "var(--btn-border)",
          borderRadius: "var(--btn-radius)",
          ...customStyles,
        }}
        {...props}
      >
        {children}
      </Button>
    );
  }
);

BrutalButton.displayName = "BrutalButton";