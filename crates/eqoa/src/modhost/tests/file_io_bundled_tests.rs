    #[test]
    fn map_search_retries_pending_journal_after_first_render() {
        let lua = mlua::Lua::new();
        lua.load(
            r#"
            renders, attempts = {}, 0
            require = function() return {step=function() end, close=function() end} end
            eqoa = {
              files = {load_json=function(path)
                if path:sub(1,1) ~= '@' then return 1 end
                attempts = attempts + 1
                if attempts == 1 then return nil, {code='not_yet'} end
                return 2
              end},
              fonts = {load=function() end},
              input = {bind=function() end},
              events = {on=function(name, callback) renders[name] = callback end},
              map = {get=function() end},
            }
        "#,
        )
        .exec()
        .unwrap();
        lua.load(include_str!(
            "../../../../../bundled-mods/eqoa_map_search/main.lua"
        ))
        .exec()
        .unwrap();
        lua.load(
            r#"
            assert(attempts == 0, 'journal requested during entry')
            renders.render({time=1})
            assert(attempts == 1)
            renders.render({time=1.5})
            assert(attempts == 1)
            renders.render({time=2})
            renders.render({time=3})
            assert(attempts == 2, 'closed panel must retry once the owner is ready')
        "#,
        )
        .exec()
        .unwrap();
    }
