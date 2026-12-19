import React from 'react';
import { InlineMath, BlockMath } from './math';

/**
 * RichText renders text that may contain LaTeX math delimiters:
 *  - $$...$$  -> display math block
 *  - $...$    -> inline math
 * Everything else is plain text.
 */
export function RichText({ text }: { text: string }) {
  const parts = React.useMemo(() => tokenize(text), [text]);

  return (
    <div className="prose prose-sm max-w-none">
      {parts.map((part, i) => {
        if (part.type === 'math-block') {
          return <BlockMath key={i} children={part.content} />;
        }
        if (part.type === 'math-inline') {
          return <InlineMath key={i} children={part.content} />;
        }
        return (
          <span key={i} className="whitespace-pre-wrap">
            {part.content}
          </span>
        );
      })}
    </div>
  );
}

// Tokenizer: splits text into {type: 'text'|'math-block'|'math-inline', content}
function tokenize(text: string): Array<{ type: string; content: string }> {
  const parts: Array<{ type: string; content: string }> = [];
  let i = 0;
  while (i < text.length) {
    // Block math: $$...$$
    if (text.startsWith('$$', i)) {
      const end = text.indexOf('$$', i + 2);
      if (end === -1) {
        parts.push({ type: 'text', content: text.slice(i) });
        break;
      }
      if (i > 0 || true) {
        // flush preceding text handled below via loop
      }
      parts.push({ type: 'math-block', content: text.slice(i + 2, end) });
      i = end + 2;
      continue;
    }
    // Inline math: $...$ (but not $$)
    if (text[i] === '$' && text[i + 1] !== '$') {
      const end = text.indexOf('$', i + 1);
      if (end === -1 || end === i + 1) {
        parts.push({ type: 'text', content: text.slice(i) });
        break;
      }
      parts.push({ type: 'math-inline', content: text.slice(i + 1, end) });
      i = end + 1;
      continue;
    }
    // Accumulate plain text until next delimiter
    let j = i + 1;
    while (
      j < text.length &&
      !text.startsWith('$$', j) &&
      !(text[j] === '$' && text[j + 1] !== '$')
    ) {
      j++;
    }
    parts.push({ type: 'text', content: text.slice(i, j) });
    i = j;
  }
  return parts;
}
