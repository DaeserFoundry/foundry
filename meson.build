project('foundry', 'rust', version: '0.1.0', meson_version: '>= 1.4')

# core imports for a Gtk/GNOME app
gnome = import('gnome')
i18n = import('i18n')

# App ID
base_id = 'com.github.daeserfoundry.foundry'

# build profiles
is_devbuild = get_option('profile') == 'development'
if is_devbuild
  profile = 'Devel'
  application_id = '@0@.@1@'.format(base_id, profile)
else
  profile = ''
  application_id = base_id
endif

# build variables
bindir = get_option('prefix') / get_option('bindir')
datadir = get_option('prefix') / get_option('datadir')
pkgdatadir = datadir / meson.project_name()

# build subdirs
subdir('data') # load app information
subdir('src') # build the damn code

# post-install phase
gnome.post_install(
  gtk_update_icon_cache: false,
  glib_compile_schemas: false,
  update_desktop_database: false,
)
