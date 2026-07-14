vim.treesitter.language.register('tvg', 'tvg')
vim.treesitter.start(0, 'tvg')
vim.wo.foldmethod = 'expr'
vim.wo.foldexpr = 'v:lua.vim.treesitter.foldexpr()'

vim.bo.commentstring = '// %s'
vim.bo.shiftwidth = 2
vim.bo.tabstop = 2
vim.bo.expandtab = true

vim.lsp.start {
  name = 'tvg',
  cmd = { 'tvg', 'lsp' },
  root_dir = vim.fs.root(0, { 'package.json', '.git' }) or vim.fn.getcwd(),
}
