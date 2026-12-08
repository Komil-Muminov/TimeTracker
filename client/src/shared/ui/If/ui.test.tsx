import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { If } from './ui';

describe('If', () => {
  it('рендерит детей только при истинном условии', () => {
    const { rerender } = render(<If condition={true}>Видно</If>);
    expect(screen.getByText('Видно')).toBeInTheDocument();

    rerender(<If condition={0}>Видно</If>);
    expect(screen.queryByText('Видно')).not.toBeInTheDocument();
  });
});
