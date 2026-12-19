import React from 'react';
import katex from 'katex';

export function InlineMath({ children }: { children: string }) {
  const html = React.useMemo(() => {
    try {
      return katex.renderToString(children, {
        throwOnError: false,
        displayMode: false,
      });
    } catch {
      return `<span>${children}</span>`;
    }
  }, [children]);

  return (
    <span
      className="inline math-inline"
      style={{ fontSize: '1em' }}
      dangerouslySetInnerHTML={{ __html: html }}
    />
  );
}

export function BlockMath({ children }: { children: string }) {
  const html = React.useMemo(() => {
    try {
      return katex.renderToString(children, {
        throwOnError: false,
        displayMode: true,
      });
    } catch {
      return `<div>${children}</div>`;
    }
  }, [children]);

  return (
    <div
      className="math-block my-2 overflow-x-auto"
      dangerouslySetInnerHTML={{ __html: html }}
    />
  );
}
