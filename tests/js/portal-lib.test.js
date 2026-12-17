import { describe, expect, it } from 'vitest';
import { firstOpenDay, formatDay, formatMoney, moveFocus, openDays } from '../../resources/js/portal/lib.js';

describe('moveFocus (the slot grid with the keyboard)', () => {
    it('moves one step with left and right, and stops at the ends', () => {
        expect(moveFocus('ArrowRight', 2, 6, 3)).toBe(3);
        expect(moveFocus('ArrowLeft', 2, 6, 3)).toBe(1);
        expect(moveFocus('ArrowLeft', 0, 6, 3)).toBe(0);
        expect(moveFocus('ArrowRight', 5, 6, 3)).toBe(5);
    });

    it('moves a row with up and down, staying where it is when there is no row', () => {
        expect(moveFocus('ArrowDown', 1, 8, 3)).toBe(4);
        expect(moveFocus('ArrowUp', 4, 8, 3)).toBe(1);
        expect(moveFocus('ArrowUp', 1, 8, 3)).toBe(1);
        expect(moveFocus('ArrowDown', 6, 8, 3)).toBe(6);
    });

    it('jumps with Home and End and ignores other keys', () => {
        expect(moveFocus('Home', 4, 8, 3)).toBe(0);
        expect(moveFocus('End', 1, 8, 3)).toBe(7);
        expect(moveFocus('a', 1, 8, 3)).toBeNull();
    });
});

describe('days', () => {
    const hours = { today: '2027-03-01', last: '2027-03-31', days: [1, 2, 3, 4, 5, 6] };

    it('finds the first open day, skipping closed weekdays', () => {
        expect(firstOpenDay({ ...hours, today: '2027-03-07' })).toBe('2027-03-08');
        expect(firstOpenDay(hours)).toBe('2027-03-01');
    });

    it('lists the next open days within the window', () => {
        expect(openDays(hours, 7)).toEqual([
            '2027-03-01', '2027-03-02', '2027-03-03', '2027-03-04', '2027-03-05', '2027-03-06', '2027-03-08',
        ]);
        expect(openDays({ ...hours, last: '2027-03-02' }, 7)).toEqual(['2027-03-01', '2027-03-02']);
    });

    it('formats a day in Spanish, whatever the timezone of the browser', () => {
        expect(formatDay('2027-03-01')).toBe('lun 1 mar');
        expect(formatDay('2027-12-31')).toBe('vie 31 dic');
    });

    it('formats money with the quetzal sign and two decimals', () => {
        expect(formatMoney('15')).toBe('Q 15.00');
        expect(formatMoney('35.5')).toBe('Q 35.50');
        expect(formatMoney('1234.5')).toBe('Q 1,234.50');
        expect(formatMoney(0)).toBe('Q 0.00');
    });
});
