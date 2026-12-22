import { memo } from "react";

export const WritingSpecimen = memo(function WritingSpecimen() {
  return (
    <article className="mx-auto max-w-prose px-8 py-9 font-serif text-base/7 text-sample-body @xl:px-10 @xl:py-12 @xl:text-lg/8 @4xl:text-xl/9">
      <h3 className="text-3xl font-semibold tracking-tight text-balance text-sample-heading @xl:text-4xl @4xl:text-5xl">
        Reading on tinted paper
      </h3>
      <p className="mt-2 font-sans text-body text-sample-muted @xl:text-sm">
        Clara Winther, 14 March
      </p>
      <hr className="mt-6 border-sample-rule" />
      <p className="mt-6 text-pretty">
        Novels are rarely printed on pure white. Most publishers choose a{" "}
        <span className="text-sample-link underline decoration-1 underline-offset-4">
          warmer stock
        </span>{" "}
        because it reflects less light, and a calm page is easier to stay with
        for an hour.
      </p>
      <blockquote className="my-6 border-l-3 border-sample-rule pl-5 text-lg/7 text-balance italic @xl:text-xl/8 @4xl:text-2xl/9">
        A good page color is one you stop noticing by the second paragraph.
      </blockquote>
      <p className="text-pretty">
        Screens follow the same rule.{" "}
        <mark className="bg-sample-highlight box-decoration-clone px-0.5 text-sample-body">
          A small step away from pure black and white
        </mark>{" "}
        keeps the contrast high and softens the edge around each letter.
      </p>
    </article>
  );
});
