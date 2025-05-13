
    mod parser {
        #![allow(dead_code)]
        #![allow(unreachable_code)]
        #![allow(unused_variables)]
        #![allow(non_snake_case)]
        #![allow(unused_braces)]
        use super::*;
        use logos::Logos;
        impl<'s> std::fmt::Display for Token<'s> {
            fn fmt(&self, fmt: &mut std::fmt::Formatter) -> Result<(), std::fmt::Error> {
                match self {
                    Token::Number((_, num)) => fmt.write_str(num),
                    Token::Ident((_, ident)) => fmt.write_str(ident),
                    Token::Semicolon(_) => fmt.write_str(";"),
                    Token::Equals(_) => fmt.write_str("="),
                    Token::Lambdarrow(_) => fmt.write_str("=>"),
                    Token::Func(_) => fmt.write_str("func"),
                    Token::LParen(_) => fmt.write_str("("),
                    Token::RParen(_) => fmt.write_str(")"),
                    Token::Return(_) => fmt.write_str("return"),
                    Token::Invalid((_, tok)) => fmt.write_str(tok),
                }
            }
        }
        fn span<'s>(lex: &mut logos::Lexer<'s, Token<'s>>) -> (Span, &'s str) {
            let slice = lex.slice();
            let span = lex.span().into();
            (span, slice)
        }
        fn only_span<'s>(lex: &mut logos::Lexer<'s, Token<'s>>) -> Span {
            lex.span().into()
        }
        const YYNOCODE: i32 = 22i32;
        const YYWILDCARD: i8 = 0;
        type YYStack<T> = std::vec::Vec<T>;
        const YYSTACKLIMIT: usize = 100usize;
        enum YYMinorType<'s> {
            YY_(::core::marker::PhantomData<Parser<'s>>),
            YY0(()),
            YY10(Option<Expr>),
            YY8(Const),
            YY3(ParseError),
            YY5(Item),
            YY6(FunctionDef),
            YY1((Span, &'s str)),
            YY2(Span),
            YY4(Ast),
            YY7(Expr),
            YY9(ParseErrors),
        }
        const YYNSTATE: i32 = 21;
        const YYNRULE: i32 = 15;
        const YYERRORSYMBOL: i32 = 11;
        #[logos(skip r"\s+")]
        pub enum Token<'s> {
            #[regex(r"[0-9]+", span)]
            Number((Span, &'s str)),
            #[regex(r"[a-zA-Z0-9_]*[a-zA-Z_][a-zA-Z0-9_]*", span)]
            Ident((Span, &'s str)),
            #[token(";", only_span)]
            Semicolon(Span),
            #[token("=", only_span)]
            Equals(Span),
            #[token("=>", only_span)]
            Lambdarrow(Span),
            #[token("func", only_span)]
            Func(Span),
            #[token("(", only_span)]
            LParen(Span),
            #[token(")", only_span)]
            RParen(Span),
            #[token("return", only_span)]
            Return(Span),
            Invalid((Span, &'s str)),
        }
        #[inline]
        fn token_value<'s>(t: Token<'s>) -> (i32, YYMinorType<'s>) {
            match t {
                Token::Number(x) => (1i32, YYMinorType::YY1(x)),
                Token::Ident(x) => (2i32, YYMinorType::YY1(x)),
                Token::Semicolon(x) => (3i32, YYMinorType::YY2(x)),
                Token::Equals(x) => (4i32, YYMinorType::YY2(x)),
                Token::Lambdarrow(x) => (5i32, YYMinorType::YY2(x)),
                Token::Func(x) => (6i32, YYMinorType::YY2(x)),
                Token::LParen(x) => (7i32, YYMinorType::YY2(x)),
                Token::RParen(x) => (8i32, YYMinorType::YY2(x)),
                Token::Return(x) => (9i32, YYMinorType::YY2(x)),
                Token::Invalid(x) => (10i32, YYMinorType::YY1(x)),
            }
        }
        fn token_build<'s>(i: i32, yy: YYMinorType<'s>) -> Option<Token<'s>> {
            match (i, yy) {
                (1i32, YYMinorType::YY1(x)) => Some(Token::Number(x)),
                (2i32, YYMinorType::YY1(x)) => Some(Token::Ident(x)),
                (3i32, YYMinorType::YY2(x)) => Some(Token::Semicolon(x)),
                (4i32, YYMinorType::YY2(x)) => Some(Token::Equals(x)),
                (5i32, YYMinorType::YY2(x)) => Some(Token::Lambdarrow(x)),
                (6i32, YYMinorType::YY2(x)) => Some(Token::Func(x)),
                (7i32, YYMinorType::YY2(x)) => Some(Token::LParen(x)),
                (8i32, YYMinorType::YY2(x)) => Some(Token::RParen(x)),
                (9i32, YYMinorType::YY2(x)) => Some(Token::Return(x)),
                (10i32, YYMinorType::YY1(x)) => Some(Token::Invalid(x)),
                _ => None,
            }
        }
        impl<'s> Token<'s> {
            pub fn into_extra(self) -> Span {
                match (self) {
                    Token::Number((e, _)) => e,
                    Token::Ident((e, _)) => e,
                    Token::Semicolon(e) => e,
                    Token::Equals(e) => e,
                    Token::Lambdarrow(e) => e,
                    Token::Func(e) => e,
                    Token::LParen(e) => e,
                    Token::RParen(e) => e,
                    Token::Return(e) => e,
                    Token::Invalid((e, _)) => e,
                }
            }
            pub fn extra(&self) -> &Span {
                match (self) {
                    Token::Number((e, _)) => e,
                    Token::Ident((e, _)) => e,
                    Token::Semicolon(e) => e,
                    Token::Equals(e) => e,
                    Token::Lambdarrow(e) => e,
                    Token::Func(e) => e,
                    Token::LParen(e) => e,
                    Token::RParen(e) => e,
                    Token::Return(e) => e,
                    Token::Invalid((e, _)) => e,
                }
            }
            pub fn extra_mut(&mut self) -> &mut Span {
                match (self) {
                    Token::Number((e, _)) => e,
                    Token::Ident((e, _)) => e,
                    Token::Semicolon(e) => e,
                    Token::Equals(e) => e,
                    Token::Lambdarrow(e) => e,
                    Token::Func(e) => e,
                    Token::LParen(e) => e,
                    Token::RParen(e) => e,
                    Token::Return(e) => e,
                    Token::Invalid((e, _)) => e,
                }
            }
        }
        static YY_ACTION: [i32; 35usize] = [
            12,
            7,
            8,
            6,
            18,
            11,
            16,
            15,
            4,
            14,
            12,
            37,
            3,
            10,
            19,
            12,
            2,
            38,
            5,
            21,
            17,
            16,
            15,
            4,
            12,
            9,
            13,
            20,
            19,
            9,
            38,
            38,
            5,
            38,
            1,
        ];
        static YY_LOOKAHEAD: [i8; 35usize] = [
            11,
            7,
            2,
            8,
            11,
            16,
            17,
            18,
            19,
            20,
            11,
            12,
            13,
            14,
            15,
            11,
            5,
            21,
            19,
            0,
            16,
            17,
            18,
            19,
            11,
            6,
            1,
            14,
            15,
            6,
            21,
            21,
            19,
            21,
            9,
        ];
        const YY_SHIFT_USE_DFLT: i32 = -7i32;
        const YY_SHIFT_COUNT: i32 = 9usize as i32;
        const YY_SHIFT_MIN: i32 = -6i32;
        const YY_SHIFT_MAX: i32 = 25i32;
        static YY_SHIFT_OFST: [i8; 10usize] = [23, 25, 25, 19, -7, -7, 11, -5, -6, 0];
        const YY_REDUCE_USE_DFLT: i32 = -12i32;
        const YY_REDUCE_COUNT: i32 = 5usize as i32;
        const YY_REDUCE_MIN: i32 = -11i32;
        const YY_REDUCE_MAX: i32 = 13i32;
        static YY_REDUCE_OFST: [i8; 6usize] = [-1, -11, 4, 13, -7, -7];
        static YY_DEFAULT: [u8; 21usize] = [
            36,
            34,
            36,
            36,
            30,
            25,
            36,
            36,
            36,
            36,
            22,
            35,
            32,
            31,
            29,
            28,
            27,
            26,
            33,
            24,
            23,
        ];
        static YY_FALLBACK: [i32; 0usize] = [];
        static YY_RULE_INFO: [i8; 15usize] = [
            12,
            13,
            13,
            14,
            14,
            15,
            16,
            17,
            17,
            17,
            18,
            19,
            19,
            20,
            20,
        ];
        struct YYStackEntry<'s> {
            stateno: i32,
            major: i32,
            minor: YYMinorType<'s>,
        }
        enum YYStatus<T> {
            Normal,
            Failed,
            Accepted(T),
        }
        impl<T> YYStatus<T> {
            fn unwrap(self) -> T {
                match self {
                    YYStatus::Accepted(t) => t,
                    _ => {
                        ::core::panicking::unreachable_display(&"accepted without data");
                    }
                }
            }
            fn is_normal(&self) -> bool {
                match self {
                    YYStatus::Normal => true,
                    _ => false,
                }
            }
        }
        pub struct Parser<'s> {
            error_count: u8,
            yystack: YYStack<YYStackEntry<'s>>,
            extra: (),
            yystatus: YYStatus<Ast>,
        }
        impl<'s> Parser<'s> {
            pub fn new() -> Self {
                Self::new_priv(())
            }
            pub fn end_of_input(mut self) -> ::core::result::Result<Ast, ParseError> {
                self.end_of_input_priv().map(|r| r.0)
            }
            pub fn parse(
                &mut self,
                token: Token<'s>,
            ) -> ::core::result::Result<(), ParseError> {
                let (a, b) = token_value(token);
                yy_parse_token(self, a, b)
            }
            fn new_priv(extra: ()) -> Self {
                let mut yystack = YYStack::new();
                yystack
                    .push(YYStackEntry {
                        stateno: 0,
                        major: 0,
                        minor: YYMinorType::YY0(()),
                    });
                Parser {
                    error_count: 0,
                    yystack,
                    extra,
                    yystatus: YYStatus::Normal,
                }
            }
            fn end_of_input_priv(
                mut self,
            ) -> ::core::result::Result<(Ast, ()), ParseError> {
                yy_parse_token(&mut self, 0, YYMinorType::YY0(()))?;
                Ok((self.yystatus.unwrap(), self.extra))
            }
        }
        fn yy_parse_token<'s>(
            yy: &mut Parser<'s>,
            yymajor: i32,
            yyminor: YYMinorType<'s>,
        ) -> ::core::result::Result<(), ParseError> {
            if !yy.yystatus.is_normal() {
                {
                    ::std::rt::begin_panic("Cannot call parse after failure");
                };
            }
            let res = yy_parse_token_2(yy, yymajor, yyminor);
            if res.is_err() {
                yy.yystatus = YYStatus::Failed;
            }
            res
        }
        fn yy_parse_token_2<'s>(
            yy: &mut Parser<'s>,
            yymajor: i32,
            yyminor: YYMinorType<'s>,
        ) -> ::core::result::Result<(), ParseError> {
            while yy.yystatus.is_normal() {
                let yyact = yy_find_shift_action(yy, yymajor);
                if yyact < YYNSTATE {
                    if !(yymajor != 0) {
                        ::core::panicking::panic("assertion failed: yymajor != 0")
                    }
                    yy_shift(yy, yyact, yymajor, yyminor)?;
                    yy.error_count = yy.error_count.saturating_sub(1);
                    break;
                } else if yyact < YYNSTATE + YYNRULE {
                    yy_reduce(yy, yyact - YYNSTATE)?;
                } else {
                    if !(yyact == YYNSTATE + YYNRULE) {
                        ::core::panicking::panic(
                            "assertion failed: yyact == YYNSTATE + YYNRULE",
                        )
                    }
                    if YYERRORSYMBOL != 0 {
                        if yymajor == 0 {
                            return Err(yy_parse_failed(yy));
                        }
                        while let Some(top) = yy.yystack.last() {
                            if top.major == YYERRORSYMBOL {
                                break;
                            }
                            let yyact = yy_find_reduce_action(yy, YYERRORSYMBOL);
                            if yyact < YYNSTATE {
                                let e = yy_syntax_error(yy, yymajor, yyminor)?;
                                yy_shift(yy, yyact, YYERRORSYMBOL, e)?;
                                break;
                            }
                            yy.yystack.pop().unwrap();
                        }
                        if yy.yystack.is_empty() {
                            return Err(yy_parse_failed(yy));
                        }
                        yy.error_count = 3;
                        break;
                    } else {
                        if yymajor == 0 {
                            return Err(yy_parse_failed(yy));
                        }
                        if yy.error_count == 0 {
                            yy_syntax_error(yy, yymajor, yyminor)?;
                        }
                        yy.error_count = 3;
                        break;
                    }
                }
            }
            Ok(())
        }
        fn yy_find_shift_action<'s>(yy: &mut Parser<'s>, look_ahead: i32) -> i32 {
            let stateno = yy.yystack.last().unwrap().stateno;
            if stateno > YY_SHIFT_COUNT {
                return YY_DEFAULT[stateno as usize] as i32;
            }
            let i = YY_SHIFT_OFST[stateno as usize] as i32;
            if i == YY_SHIFT_USE_DFLT {
                return YY_DEFAULT[stateno as usize] as i32;
            }
            if !(look_ahead != YYNOCODE) {
                ::core::panicking::panic("assertion failed: look_ahead != YYNOCODE")
            }
            let i = i + look_ahead;
            if i < 0 || i >= YY_ACTION.len() as i32
                || YY_LOOKAHEAD[i as usize] as i32 != look_ahead
            {
                if look_ahead > 0 {
                    if (look_ahead as usize) < YY_FALLBACK.len() {
                        let fallback = YY_FALLBACK[look_ahead as usize];
                        if fallback != 0 {
                            return yy_find_shift_action(yy, fallback);
                        }
                    }
                    if YYWILDCARD > 0 {
                        let j = i - look_ahead + (YYWILDCARD as i32);
                        if j >= 0 && j < YY_ACTION.len() as i32
                            && YY_LOOKAHEAD[j as usize] == YYWILDCARD
                        {
                            return YY_ACTION[j as usize] as i32;
                        }
                    }
                }
                return YY_DEFAULT[stateno as usize] as i32;
            } else {
                return YY_ACTION[i as usize] as i32;
            }
        }
        fn yy_find_reduce_action<'s>(yy: &mut Parser<'s>, look_ahead: i32) -> i32 {
            let stateno = yy.yystack.last().unwrap().stateno;
            if YYERRORSYMBOL != 0 && stateno > YY_REDUCE_COUNT {
                return YY_DEFAULT[stateno as usize] as i32;
            }
            if !(stateno <= YY_REDUCE_COUNT) {
                ::core::panicking::panic("assertion failed: stateno <= YY_REDUCE_COUNT")
            }
            let i = YY_REDUCE_OFST[stateno as usize] as i32;
            if !(i != YY_REDUCE_USE_DFLT) {
                ::core::panicking::panic("assertion failed: i != YY_REDUCE_USE_DFLT")
            }
            if !(look_ahead != YYNOCODE) {
                ::core::panicking::panic("assertion failed: look_ahead != YYNOCODE")
            }
            let i = i + look_ahead;
            if YYERRORSYMBOL != 0
                && (i < 0 || i >= YY_ACTION.len() as i32
                    || YY_LOOKAHEAD[i as usize] as i32 != look_ahead)
            {
                return YY_DEFAULT[stateno as usize] as i32;
            }
            if !(i >= 0 && i < YY_ACTION.len() as i32) {
                ::core::panicking::panic(
                    "assertion failed: i >= 0 && i < YY_ACTION.len() as i32",
                )
            }
            if !(YY_LOOKAHEAD[i as usize] as i32 == look_ahead) {
                ::core::panicking::panic(
                    "assertion failed: YY_LOOKAHEAD[i as usize] as i32 == look_ahead",
                )
            }
            return YY_ACTION[i as usize] as i32;
        }
        fn yy_shift<'s>(
            yy: &mut Parser<'s>,
            new_state: i32,
            yymajor: i32,
            yyminor: YYMinorType<'s>,
        ) -> ::core::result::Result<(), ParseError> {
            if YYSTACKLIMIT != 0 && yy.yystack.len() >= YYSTACKLIMIT {
                let token = token_build(yymajor, yyminor);
                let extra = &mut yy.extra;
                return Err({ StackOverflowSnafu.fail::<()>().unwrap_err() });
            }
            yy.yystack
                .push(YYStackEntry {
                    stateno: new_state,
                    major: yymajor,
                    minor: yyminor,
                });
            Ok(())
        }
        fn yy_parse_failed<'s>(yy: &mut Parser<'s>) -> ParseError {
            yy.yystack.clear();
            let extra = &mut yy.extra;
            { UnrecoverableSnafu.fail::<()>().unwrap_err() }
        }
        fn yy_syntax_error_2<'s>(
            yy: &mut Parser<'s>,
            yymajor: i32,
            yyminor: YYMinorType<'s>,
        ) -> ::core::result::Result<ParseError, ParseError> {
            let token = token_build(yymajor, yyminor);
            let extra = &mut yy.extra;
            {
                match token {
                    Some(token) => {
                        Ok(ParseError::BadToken {
                            span: *token.extra(),
                        })
                    }
                    None => Err(ParseError::EndOfInput),
                }
            }
        }
        fn yy_syntax_error<'s>(
            yy: &mut Parser<'s>,
            yymajor: i32,
            yyminor: YYMinorType<'s>,
        ) -> ::core::result::Result<YYMinorType<'s>, ParseError> {
            let e = yy_syntax_error_2(yy, yymajor, yyminor)?;
            Ok(YYMinorType::YY3(e))
        }
        fn yy_reduce<'s>(
            yy: &mut Parser<'s>,
            yyruleno: i32,
        ) -> ::core::result::Result<(), ParseError> {
            let yygotominor: YYMinorType<'s> = match (yyruleno, &mut yy.extra) {
                (0i32, extra) => {
                    let yyp0 = yy.yystack.pop().unwrap();
                    let yyres: Ast = match (yyp0.minor) {
                        (YYMinorType::YY4(_A)) => _A,
                        _ => {
                            ::core::panicking::unreachable_display(
                                &"impossible pattern",
                            );
                        }
                    };
                    YYMinorType::YY4(yyres)
                }
                (1i32, extra) => {
                    let yyp0 = yy.yystack.pop().unwrap();
                    let yyres: Ast = match (yyp0.minor) {
                        (YYMinorType::YY5(item)) => {
                            Ast {
                                items: <[_]>::into_vec(::alloc::boxed::box_new([item])),
                            }
                        }
                        _ => {
                            ::core::panicking::unreachable_display(
                                &"impossible pattern",
                            );
                        }
                    };
                    YYMinorType::YY4(yyres)
                }
                (2i32, extra) => {
                    let yyp1 = yy.yystack.pop().unwrap();
                    let yyp0 = yy.yystack.pop().unwrap();
                    let yyres: Ast = match (yyp0.minor, yyp1.minor) {
                        (YYMinorType::YY4(mut ast), YYMinorType::YY5(item)) => {
                            ast.items.push(item);
                            ast
                        }
                        _ => {
                            ::core::panicking::unreachable_display(
                                &"impossible pattern",
                            );
                        }
                    };
                    YYMinorType::YY4(yyres)
                }
                (3i32, extra) => {
                    let yyp0 = yy.yystack.pop().unwrap();
                    let yyres: Item = match (yyp0.minor) {
                        (YYMinorType::YY6(def)) => Item::FunctionDef(def),
                        _ => {
                            ::core::panicking::unreachable_display(
                                &"impossible pattern",
                            );
                        }
                    };
                    YYMinorType::YY5(yyres)
                }
                (4i32, extra) => {
                    let yyp0 = yy.yystack.pop().unwrap();
                    let yyres: Item = match (yyp0.minor) {
                        (YYMinorType::YY9(err)) => Item::Error(err),
                        _ => {
                            ::core::panicking::unreachable_display(
                                &"impossible pattern",
                            );
                        }
                    };
                    YYMinorType::YY5(yyres)
                }
                (5i32, extra) => {
                    let yyp5 = yy.yystack.pop().unwrap();
                    let yyp4 = yy.yystack.pop().unwrap();
                    let yyp3 = yy.yystack.pop().unwrap();
                    let yyp2 = yy.yystack.pop().unwrap();
                    let yyp1 = yy.yystack.pop().unwrap();
                    let yyp0 = yy.yystack.pop().unwrap();
                    let yyres: FunctionDef = match (
                        yyp0.minor,
                        yyp1.minor,
                        yyp2.minor,
                        yyp3.minor,
                        yyp4.minor,
                        yyp5.minor,
                    ) {
                        (_, YYMinorType::YY1(name), _, _, _, YYMinorType::YY7(body)) => {
                            FunctionDef {
                                name: name.1.into(),
                                body,
                            }
                        }
                        _ => {
                            ::core::panicking::unreachable_display(
                                &"impossible pattern",
                            );
                        }
                    };
                    YYMinorType::YY6(yyres)
                }
                (6i32, extra) => {
                    let yyp0 = yy.yystack.pop().unwrap();
                    let yyres: Expr = match (yyp0.minor) {
                        (YYMinorType::YY7(_A)) => _A,
                        _ => {
                            ::core::panicking::unreachable_display(
                                &"impossible pattern",
                            );
                        }
                    };
                    YYMinorType::YY7(yyres)
                }
                (7i32, extra) => {
                    let yyp0 = yy.yystack.pop().unwrap();
                    let yyres: Expr = match (yyp0.minor) {
                        (YYMinorType::YY8(value)) => Expr::Literal(value),
                        _ => {
                            ::core::panicking::unreachable_display(
                                &"impossible pattern",
                            );
                        }
                    };
                    YYMinorType::YY7(yyres)
                }
                (8i32, extra) => {
                    let yyp1 = yy.yystack.pop().unwrap();
                    let yyp0 = yy.yystack.pop().unwrap();
                    let yyres: Expr = match (yyp0.minor, yyp1.minor) {
                        (_, YYMinorType::YY10(value)) => {
                            Expr::Return(value.map(Box::new))
                        }
                        _ => {
                            ::core::panicking::unreachable_display(
                                &"impossible pattern",
                            );
                        }
                    };
                    YYMinorType::YY7(yyres)
                }
                (9i32, extra) => {
                    let yyp0 = yy.yystack.pop().unwrap();
                    let yyres: Expr = match (yyp0.minor) {
                        (YYMinorType::YY9(err)) => Expr::Error(err),
                        _ => {
                            ::core::panicking::unreachable_display(
                                &"impossible pattern",
                            );
                        }
                    };
                    YYMinorType::YY7(yyres)
                }
                (10i32, extra) => {
                    let yyp0 = yy.yystack.pop().unwrap();
                    let yyres: Const = match (yyp0.minor) {
                        (YYMinorType::YY1(value)) => Const::Number(value.1.to_string()),
                        _ => {
                            ::core::panicking::unreachable_display(
                                &"impossible pattern",
                            );
                        }
                    };
                    YYMinorType::YY8(yyres)
                }
                (11i32, extra) => {
                    let yyp0 = yy.yystack.pop().unwrap();
                    let yyres: ParseErrors = match (yyp0.minor) {
                        (YYMinorType::YY3(err)) => {
                            ParseErrors {
                                source: err,
                                rest: ::alloc::vec::Vec::new(),
                            }
                        }
                        _ => {
                            ::core::panicking::unreachable_display(
                                &"impossible pattern",
                            );
                        }
                    };
                    YYMinorType::YY9(yyres)
                }
                (12i32, extra) => {
                    let yyp1 = yy.yystack.pop().unwrap();
                    let yyp0 = yy.yystack.pop().unwrap();
                    let yyres: ParseErrors = match (yyp0.minor, yyp1.minor) {
                        (YYMinorType::YY9(mut errors), YYMinorType::YY3(err)) => {
                            errors.rest.push(err);
                            errors
                        }
                        _ => {
                            ::core::panicking::unreachable_display(
                                &"impossible pattern",
                            );
                        }
                    };
                    YYMinorType::YY9(yyres)
                }
                (13i32, extra) => {
                    let yyres: Option<Expr> = match () {
                        () => None,
                        _ => {
                            ::core::panicking::unreachable_display(
                                &"impossible pattern",
                            );
                        }
                    };
                    YYMinorType::YY10(yyres)
                }
                (14i32, extra) => {
                    let yyp0 = yy.yystack.pop().unwrap();
                    let yyres: Option<Expr> = match (yyp0.minor) {
                        (YYMinorType::YY7(_A)) => Some(_A),
                        _ => {
                            ::core::panicking::unreachable_display(
                                &"impossible pattern",
                            );
                        }
                    };
                    YYMinorType::YY10(yyres)
                }
                _ => {
                    ::core::panicking::unreachable_display(&"no rule to apply");
                }
            };
            let yygoto = YY_RULE_INFO[yyruleno as usize] as i32;
            let yyact = yy_find_reduce_action(yy, yygoto);
            if yyact < YYNSTATE {
                yy_shift(yy, yyact, yygoto, yygotominor)?;
                Ok(())
            } else {
                if !(yyact == YYNSTATE + YYNRULE + 1) {
                    ::core::panicking::panic(
                        "assertion failed: yyact == YYNSTATE + YYNRULE + 1",
                    )
                }
                if let YYMinorType::YY4(root) = yygotominor {
                    yy.yystatus = YYStatus::Accepted(root);
                    yy.yystack.clear();
                } else {
                    {
                        ::core::panicking::unreachable_display(&"unexpected root type");
                    };
                }
                Ok(())
            }
        }
    }
