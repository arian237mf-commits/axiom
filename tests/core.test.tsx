import React from 'react'
import {it,expect} from 'vitest'
import {render,screen} from '@testing-library/react'
import {Modal,optionsFor} from '../src/app/context'
it('names a dialog and resolves links',()=>{render(<Modal title="کتاب" close={()=>{}}>ملک</Modal>);expect(screen.getByRole('dialog').getAttribute('aria-label')).toEqual('کتاب');expect(optionsFor(['resources'])).toEqual([])})
import {Markdown} from '../src/features/Learning'
import {parseIcs,writeIcs} from '../src/contracts/ics'
it('sanitizes hostile content and renders math offline',()=>{const v=render(<Markdown text={'کَتاب $x^2$ <script>alert(1)</script> ![x](http://example.test/x)'} />);expect(v.container.querySelector('script,img')).toBeNull();expect(v.container.querySelector('.katex')).toBeTruthy()})
it('calendar format round trip',()=>{const text=writeIcs([{id:'a',title:'امتحان',start_at_ms:60000,end_at_ms:120000}]);expect(parseIcs(text,'UTC')[0].data.start).toBe('00:01');expect(()=>parseIcs(text.replace('DTSTART','RRULE:FREQ=DAILY\r\nDTSTART'),'UTC')).toThrow()})
