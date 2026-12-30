import { Button as ButtonPrimitive } from "@base-ui/react/button";
import { cn } from "@lib/utils";
import { cva, type VariantProps } from "class-variance-authority";
import type { ComponentProps } from "react";

const buttonVariants = cva(
  "inline-flex shrink-0 items-center justify-center rounded-full whitespace-nowrap transition-colors *:pointer-events-none *:shrink-0 data-disabled:opacity-40",
  {
    variants: {
      variant: {
        regular:
          "h-7 gap-1.5 bg-fill px-3.5 font-medium hover:bg-fill-hover active:bg-fill-active",
        icon: "size-8 text-label-secondary *:size-4 hover:bg-fill-hover hover:text-label active:bg-fill-active",
        toolbar:
          "h-7 w-9 text-label *:size-4 hover:bg-fill active:bg-fill-active aria-pressed:*:fill-current compact:w-8",
      },
    },
    defaultVariants: { variant: "regular" },
  },
);

type ButtonProps = Omit<ComponentProps<typeof ButtonPrimitive>, "className"> &
  VariantProps<typeof buttonVariants> & { className?: string };

export function Button({ className, variant, ...props }: ButtonProps) {
  return (
    <ButtonPrimitive
      className={cn(buttonVariants({ variant }), className)}
      {...props}
    />
  );
}
