import assert from 'node:assert/strict'
import { Given, When, Then } from '@cucumber/cucumber'

Given('the board welcomes strangers', async function () {
  const welcomes = await this.board.welcomesStrangers()
  assert.equal(
    welcomes,
    true,
    'this board keeps no account for strangers; start it with the knob set',
  )
})

When('a stranger adds a remark', async function () {
  this.remark = `A remark from a stranger ${Date.now().toString(36)}`
  this.answer = await this.board.addRemarkAsStranger(this.remark)
})

When('a stranger starts a subject', async function () {
  this.started = await this.board.startSubjectAsStranger()
})

When('a stranger tries to change the subject', async function () {
  this.answer = await this.board.changeSubjectAsStranger()
})

When('a stranger asks for the bookmarks', async function () {
  this.answer = await this.board.askForTheBookmarksAsStranger()
})

Then('the remark is under the name the board keeps for strangers', async function () {
  const author = await this.board.remarkAuthorOn(this.remark)
  assert.equal(
    author,
    this.board.strangerName(),
    `the remark should be under ${this.board.strangerName()}, was under ${author}`,
  )
})

Then('the board takes the subject', function () {
  assert.equal(
    this.started.accepted,
    true,
    `the board should take a subject from a stranger, answered ${this.started.status}`,
  )
})

Then('the subject is under the name the board keeps for strangers', function () {
  assert.equal(this.started.author, this.board.strangerName())
})

Then('the subject waits for a moderator', function () {
  assert.equal(
    this.started.pending,
    true,
    'a subject from a stranger should wait, as one from anybody plain does',
  )
})

Then('the change is refused', function () {
  assert.equal(
    this.answer.accepted,
    false,
    `a stranger should not change what was written, answered ${this.answer.status}`,
  )
})

Then('the ask is refused', function () {
  assert.equal(
    this.answer.accepted,
    false,
    `a stranger should not read an account's own list, answered ${this.answer.status}`,
  )
})

When('another stranger adds a remark', async function () {
  this.second = `A remark from another stranger ${Date.now().toString(36)}`
  this.answer = await this.board.addRemarkAsStranger(this.second)
})

Then('that remark is on the subject too', async function () {
  assert.equal(
    this.answer.accepted,
    true,
    `one stranger should not hold back the next, answered ${this.answer.status}`,
  )
  const found = await this.board.remarksOn(this.second)
  assert.equal(found.present, true, 'the second remark should be on the subject')
})
