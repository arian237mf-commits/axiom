import React from 'react'
import {it,expect} from 'vitest'
import {render,screen} from '@testing-library/react'
import {Modal,optionsFor} from '../src/app/context'
it('names a dialog and resolves links',()=>{render(<Modal title="کتاب" close={()=>{}}>ملک</Modal>);expect(screen.getByRole('dialog').getAttribute('aria-label')).toEqual('کتاب');expect(optionsFor(['resources'])).toEqual([])})
